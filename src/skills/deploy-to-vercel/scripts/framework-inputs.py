"""Read a framework override or dependency names for Vercel preset selection."""

import json
import re
import shlex
import sys
from pathlib import Path

package = Path(sys.argv[1])
config_path = package.with_name("vercel.json")
config = json.loads(config_path.read_text()) if config_path.exists() else {}
if "framework" in config:
    framework = config["framework"]
    if framework is not None and not (isinstance(framework, str) and re.fullmatch(r"[a-z0-9-]+", framework)):
        sys.exit("Invalid framework in vercel.json")
    print("framework=" + (framework or "null"))
    sys.exit(0)

manifest = json.loads(package.read_text()) if package.exists() else {}
dependencies = set(manifest.get("dependencies", {})) | set(manifest.get("devDependencies", {}))
storybook = {name for name in dependencies if name == "storybook" or name.startswith("@storybook/")}
EXTERNAL_PACKAGE = object()
scripts = manifest.get("scripts", {})
# Recognize literal arguments and success chains. Leave other shell syntax to Vercel.
token = re.compile(r"""[ \t]+|&&|;|'[^']*'|"[^"\\$\x60]*"|[a-zA-Z0-9_@%+=:,./-]+""")


def target_for_command(words, active):
    environment = {}
    while words:
        if re.match(r"^[a-zA-Z_]\w*=", words[0]):
            key, value = words[0].split("=", 1)
            environment[key.lower()] = value
        elif words[0] != "env":
            break
        words = words[1:]
    if not words:
        return None

    program, *args = words
    if program in ("pnpm", "yarn", "npm", "npx"):
        if program == "npm":
            options = args[:args.index("--")] if "--" in args else args
            # npm resolves these commands against another package's scripts.
            workspaces = environment.get("npm_config_workspaces", "")
            if environment.get("npm_config_workspace") or workspaces not in ("", "0", "false"):
                return EXTERNAL_PACKAGE
            if any(arg.startswith(("-w", "-C=", "--workspace=", "--prefix="))
                   or (arg.startswith("--workspaces=") and arg != "--workspaces=false")
                   or arg in {"-C", "--workspace", "--workspaces", "--prefix"}
                   for arg in options):
                return EXTERNAL_PACKAGE
        mode = args.pop(0) if args and args[0] in ("exec", "run", "run-script") else None
        if args[:1] == ["--"]:
            args.pop(0)
        if not args:
            return "null"
        name, *args = args
        if mode in ("run", "run-script") or (mode is None and program in ("pnpm", "yarn") and name in scripts):
            if args[:1] == ["--"]:
                args.pop(0)
            if name in active:
                return "null"
            return target_for_script(scripts.get(name), args, (*active, name))
        if program == "npm" and mode is None:
            return "null"
        program = name
    if args[:1] == ["build"] and (program in ("vite", "storybook", "next") or program in dependencies):
        return program
    if program in ("echo", "printf", "tsc"):
        return None
    return "null"


def target_for_script(script, args, active):
    if not isinstance(script, str):
        return "null"
    commands = [[]]
    parts = []
    position = 0
    while position < len(script):
        match = token.match(script, position)
        if not match:
            return "null"
        word = match[0]
        position = match.end()
        if word in ("&&", ";"):
            commands.append([])
        elif not word.isspace():
            # The shell joins adjacent quoted and unquoted pieces into one argument.
            parts.append(shlex.split(word)[0])
            if position == len(script) or script[position] in " \t;&":
                commands[-1].append("".join(parts))
                parts.clear()
    commands[-1].extend(args)
    targets = {target_for_command(command, active) for command in commands} - {None}
    if EXTERNAL_PACKAGE in targets:
        return EXTERNAL_PACKAGE
    return targets.pop() if len(targets) == 1 else "null"


if config.get("buildCommand") is not None:
    target = target_for_script(config["buildCommand"], [], ())
else:
    target = target_for_script(scripts["build"], [], ("build",)) if "build" in scripts else None
if target is EXTERNAL_PACKAGE:
    print("framework=null")
    sys.exit(0)

if storybook:
    if target in ("null", "storybook"):
        print("framework=" + target)
        sys.exit(0)
    if target == "vite":
        # These framework presets use Vite to build the application itself.
        vite_frameworks = {"@sveltejs/kit", "svelte", "@tanstack/start"}
        dependencies = {"vite"} | (dependencies & vite_frameworks)
    elif target is not None:
        # Let the preset table map the identified framework, for example next to nextjs.
        dependencies = {target}
    elif "vite" in dependencies:
        dependencies -= storybook
for name in sorted(dependencies):
    print(name)
