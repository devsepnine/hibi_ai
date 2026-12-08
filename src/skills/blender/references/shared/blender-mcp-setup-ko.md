# Blender MCP 연결 방법

[BlenderMCP](https://github.com/ahujasid/blender-mcp)를 Cursor 또는 Claude Code에 연결하면 Blender Skills Pack이 Blender에서 직접 작업을 실행할 수 있습니다.

## 전제조건

| 요구 사항 | 버전 |
|-------------|---------|
| Blender | 3.0+ |
| 파이썬 | 3.10+, 3.11 권장 |
| uv 패키지 관리자 | 최신 |

### Windows에서 uv 설치

```powershell
powershell -c "irm https://astral.sh/uv/install.ps1 | iex"
```

PATH에 uv를 추가합니다.

```powershell
$localBin = "$env:USERPROFILE\.local\bin"
$userPath = [Environment]::GetEnvironmentVariable("Path", "User")
[Environment]::SetEnvironmentVariable("Path", "$userPath;$localBin", "User")
```

설치 후 사용하는 MCP 클라이언트를 다시 시작한다.

## 1단계: Blender 애드온 설치

1. BlenderMCP 저장소에서 [`addon.py`](https://github.com/ahujasid/blender-mcp/raw/main/addon.py)를 다운로드하세요.
2. 블렌더 열기 → 편집 → 환경 설정 → 부가 기능
3. 설치...를 클릭하고 → `addon.py`를 선택합니다.
4. 애드온 목록에서 **Interface: Blender MCP**를 활성화한다.

선택 사항: 편집 → 기본 설정 → 추가 기능 → Sketchfab, Hyper3D, Hunyuan3D용 Blender MCP에 API 키를 저장합니다.

## 2단계: Blender 연결 시작

1. Blender 3D View에서 N을 눌러 사이드바를 엽니다.
2. BlenderMCP 탭을 엽니다.
3. 선택적으로 에셋 다운로드를 위한 Poly Haven 활성화
4. **Connect to Claude**를 누른다.

애드온은 기본적으로 `localhost:9876`에서 연결을 기다린다.

## 3단계: MCP 클라이언트 구성

### Cursor

프로젝트의 `.cursor/mcp.json`에 Blender 서버를 설정하고 uv를 설치한다. [원본 Cursor 설정 예제](https://github.com/arjun988/blender-skills/blob/904f095d8f36a6e72adaebb08d07f884a074743d/.cursor/mcp.json)

1. Cursor를 완전히 종료하고 다시 시작하세요.
2. 설정 → MCP를 열고 `blender` 서버가 나타나는지 확인하세요.
3. Blender 애드온이 연결됨으로 표시되는지 확인하세요.

Windows용 Cursor에서 `uvx`를 찾지 못하면 실행 파일의 절대 경로를 사용한다.

```json
{
  "mcpServers": {
    "blender": {
      "command": "C:\\Users\\YOUR_USER\\.local\\bin\\uvx.exe",
      "args": ["--python", "3.11", "blender-mcp"],
      "env": {
        "BLENDER_HOST": "localhost",
        "BLENDER_PORT": "9876"
      }
    }
  }
}
```

PowerShell에서 `(Get-Command uvx.exe).Source`로 실행 파일 경로를 확인한다.

### 클로드 코드 CLI

#### macOS 및 Linux

```bash
claude mcp add blender -- uvx --python 3.11 blender-mcp
```

#### Windows PowerShell

```powershell
claude mcp add blender -- uvx.exe --python 3.11 blender-mcp
```

프로젝트의 `.mcp.json`에 서버를 추가할 수도 있다. [원본 Claude Code 설정 예제](https://github.com/arjun988/blender-skills/blob/904f095d8f36a6e72adaebb08d07f884a074743d/.mcp.json)

### 클로드 데스크탑

macOS에서는 `command -v uvx`로 실행 파일의 절대 경로를 확인하고 아래 `claude_desktop_config.json`의 예시 경로를 교체한다.

```json
{
  "mcpServers": {
    "blender": {
      "command": "/opt/homebrew/bin/uvx",
      "args": ["--python", "3.11", "blender-mcp"],
      "env": {
        "BLENDER_HOST": "localhost",
        "BLENDER_PORT": "9876"
      }
    }
  }
}
```

Windows에서 uvx가 PATH에 있으면 다음 설정을 사용한다.

```json
{
  "mcpServers": {
    "blender": {
      "command": "cmd",
      "args": ["/c", "uvx", "--python", "3.11", "blender-mcp"],
      "env": {
        "BLENDER_HOST": "localhost",
        "BLENDER_PORT": "9876"
      }
    }
  }
}
```

## 4단계: 연결 확인

1. 블렌더 애드온: 연결 상태
2. 설정한 MCP 클라이언트에 Blender 도구가 표시되는지 확인한다.
3. 테스트 프롬프트: *"현재 Blender 장면 정보 가져오기"*

예상되는 도구에는 장면 검사, 객체 생성, 재질 할당, 뷰포트 스크린샷 및 Python 실행이 포함됩니다.

## 환경 변수

| 변수 | 기본값 | 목적 |
|----------|---------|---------|
| `BLENDER_HOST` | `localhost` | Blender 소켓 호스트 |
| `BLENDER_PORT` | `9876` | Blender 소켓 포트 |
| `DISABLE_TELEMETRY` | 설정되지 않음 | `true`로 설정하면 원격 측정을 끈다. |
| `BLENDERMCP_SKETCHFAB_API_KEY` | | Sketchfab 다운로드 |
| `BLENDERMCP_HYPER3D_API_KEY` | | Hyper3D 생성 |

## 문제 해결

| 이슈 | 수정 |
|-------|-----|
| `spawn uvx ENOENT` | MCP 설정에 macOS의 `uvx` 또는 Windows의 `uvx.exe` 절대 경로를 입력한다 |
| 연결이 거부되었습니다. | Blender 애드온을 시작하세요. 연결을 클릭하세요 |
| 첫 번째 명령이 실패했습니다. | 다시 시도하세요. 첫 번째 호출이 가끔 시간이 초과되는 경우가 있습니다. |
| 포트 충돌 | 하나의 클라이언트인 Cursor OR Claude Desktop에서만 MCP를 실행하세요. |
| Python 버전 오류 | 인수에 `--python 3.11`을 지정한다. |
| 오래된 캐시 | `uv cache clean blender-mcp && uvx --refresh blender-mcp` |

## 보안 노트

`execute_blender_code` 도구는 Blender에서 임의의 Python을 실행합니다. 장면 변경 시 [저장 지침](mcp-tools-ko.md)을 따른다. 조회는 저장 없이 실행한다.

## MCP 실행 가이드

연결한 뒤에는 각 지침에서 제공하는 MCP 작업 절차를 따른다.

- [Blender MCP 연동 규칙](mcp-integration-ko.md), 에이전트 프로토콜
- [Blender MCP 도구 목록](mcp-tools-ko.md), 도구 카탈로그

## 링크

- [BlenderMCP GitHub](https://github.com/ahujasid/blender-mcp)
- [BlenderMCP 공식 사이트](https://blendermcp.org/)
- [uv 설치](https://docs.astral.sh/uv/getting-started/installation/)
