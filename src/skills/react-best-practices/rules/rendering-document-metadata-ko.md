---
title: Use React 19 Native Document Metadata, Not Manual Head Mutation
impact: MEDIUM
impactDescription: removes side-effect hooks; metadata streams with SSR and hoists automatically
tags: react19, metadata, seo, ssr, streaming
---

## 수동 head 조작 대신 React 19의 네이티브 Document Metadata를 사용한다

React 19는 페이지가 렌더한 title, 설명 meta, canonical link를 문서 head에 배치한다. 같은 태그를 여러 컴포넌트가 제공하면 중복될 수 있다. 페이지에서 한 컴포넌트가 이 값들을 소유하고 반복해서 렌더하는 게시물은 본문만 표시하도록 한다.

### 잘못된 예, 명령형 head 조작

```tsx
function BlogPost({ post }: { post: Post }) {
  useEffect(() => {
    document.title = post.title
    // separate effect for meta tags...
  }, [post.title])

  return <article>{post.body}</article>
}
```

문제점: 클라이언트에서만 실행됨, SSR 없음, paint 이후에 실행됨, 복원을 위한 cleanup 필요, 두 컴포넌트가 같은 태그를 설정해도 중복 제거되지 않음.

### 올바른 예, 컴포넌트 내부에 metadata 요소를 인라인으로 둔다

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

페이지 제목·설명·canonical URL은 페이지 소유자가 한 번 제공한다. Next.js App Router에서는 라우트의 `metadata` 또는 `generateMetadata`로 관리할 수 있다. 같은 항목을 본문에서도 다시 선언하지 않는다.

### 스타일시트 공유

같은 스타일시트를 여러 컴포넌트가 요청하면 동일한 href와 precedence를 지정한다. React는 이 링크를 head에 한 번 배치하며 precedence 그룹에 따라 순서를 관리한다.

```tsx
<link rel="stylesheet" href="/styles/post.css" precedence="default" />
```

참고: [React 19 Document Metadata](https://react.dev/blog/2024/12/05/react-19#support-for-metadata-tags)
