---
title: Use React 19 Native Document Metadata, Not Manual Head Mutation
impact: MEDIUM
impactDescription: removes side-effect hooks; metadata streams with SSR and hoists automatically
tags: react19, metadata, seo, ssr, streaming
---

## Use React 19 Native Document Metadata, Not Manual Head Mutation

React 19 places the page’s title, description meta tag, and canonical link in the document head. Multiple components can still emit duplicate tags. Let one component own these values for each page and let repeated post components render only their content.

### Incorrect, imperative head mutation

```tsx
function BlogPost({ post }: { post: Post }) {
  useEffect(() => {
    document.title = post.title
    // separate effect for meta tags...
  }, [post.title])

  return <article>{post.body}</article>
}
```

Problems: runs only on the client with no SSR, fires after paint, needs
cleanup to restore, doesn't dedupe if two components set the same tag.

### Correct, metadata elements inline with the component

```tsx
function PostPage({ post }: { post: Post }) {
  return (
    <>
      <title>{post.title}</title>
      <meta name="author" content={post.author} />
      <meta name="description" content={post.excerpt} />
      <link rel="canonical" href={`https://example.com/posts/${post.slug}`} />
      <BlogPost post={post} />
    </>
  )
}

function BlogPost({ post }: { post: Post }) {
  return <article>{post.body}</article>
}
```

Declare the page title, description, and canonical URL once in the page owner. In the Next.js App Router, the route can own them through `metadata` or `generateMetadata`. Each field needs a single owner.

### Share a stylesheet

When several components request the same stylesheet, supply the same href and precedence. React places the stylesheet in the head once and orders it with its precedence group.

```tsx
<link rel="stylesheet" href="/styles/post.css" precedence="default" />
```

Reference: [React 19 Document Metadata](https://react.dev/blog/2024/12/05/react-19#support-for-metadata-tags)
