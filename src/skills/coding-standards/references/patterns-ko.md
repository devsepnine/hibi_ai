# Common Patterns

## API 응답 형식

응답 상태를 판별자로 사용해 각 상태에서 허용되는 필드를 표현한다. HTTP 응답 형식과 페이지네이션 예제는 `backend-patterns`의 API 설계를 참고한다.

## Custom Hooks 패턴

```typescript
export function useDebounce<T>(value: T, delay: number): T {
  const [debouncedValue, setDebouncedValue] = useState<T>(value)

  useEffect(() => {
    const handler = setTimeout(() => setDebouncedValue(value), delay)
    return () => clearTimeout(handler)
  }, [value, delay])

  return debouncedValue
}
```

## Repository 패턴

```typescript
interface Repository<T> {
  findAll(filters?: Filters): Promise<T[]>
  findById(id: string): Promise<T | null>
  create(data: CreateDto): Promise<T>
  update(id: string, data: UpdateDto): Promise<T>
  delete(id: string): Promise<void>
}
```

## 프로젝트 템플릿

기존 앱에 기능을 추가할 때는 인접한 구현과 프로젝트의 개발 지침을 따른다. 새 프로젝트의 시작 구조를 선택하는 작업이라면 템플릿의 의존성, 지원 버전, 유지관리 상태가 요구사항에 맞는지 확인한다.
