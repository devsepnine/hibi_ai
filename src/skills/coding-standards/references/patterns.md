# Common Patterns

## API Response Format

Use a discriminant to express which fields are valid in each response state. For the HTTP envelope and pagination example, see API Design in `backend-patterns`.

## Custom Hooks Pattern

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

## Repository Pattern

```typescript
interface Repository<T> {
  findAll(filters?: Filters): Promise<T[]>
  findById(id: string): Promise<T | null>
  create(data: CreateDto): Promise<T>
  update(id: string, data: UpdateDto): Promise<T>
  delete(id: string): Promise<void>
}
```

## Project templates

For a feature in an existing application, follow the surrounding implementation and project guidance. When choosing a starting point for a new project, check the template's dependencies, supported versions, and maintenance against the requirements.
