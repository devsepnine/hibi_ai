# Repository, Service, Middleware Patterns

Full code samples for the three-tier layering referenced in `SKILL.md`.

## Repository, Supabase

```typescript
class SupabaseMarketQueries implements Pick<MarketRepository, 'findAll' | 'findByIds'> {
  async findAll(filters?: MarketFilters): Promise<Market[]> {
    let query = supabase.from('markets').select('*')
    if (filters?.status) query = query.eq('status', filters.status)
    if (filters?.limit !== undefined) query = query.limit(filters.limit)
    const { data, error } = await query
    if (error) throw new Error(error.message)
    return data
  }

  async findByIds(ids: readonly string[]): Promise<readonly Market[]> {
    if (ids.length === 0) return []
    const { data, error } = await supabase.from('markets').select('*').in('id', ids)
    if (error) throw new Error(error.message)
    return data
  }
}
```

## Service Layer

This service uses the project’s embedding and vector search functions. Here the score is a distance, so the closest market comes first.

```typescript
class MarketService {
  constructor(private marketRepo: Pick<MarketRepository, 'findByIds'>) {}

  async searchMarkets(query: string, limit = 10): Promise<Market[]> {
    const embedding = await generateEmbedding(query)
    const results = await vectorSearch(embedding, limit)
    const markets = await this.marketRepo.findByIds(results.map(r => r.id))
    return [...markets].sort((a, b) => {
      const sa = results.find(r => r.id === a.id)?.score ?? 0
      const sb = results.find(r => r.id === b.id)?.score ?? 0
      return sa - sb
    })
  }
}
```

## Middleware, Next.js style

```typescript
import { ApiError } from './error-handling'
import { verifyBearer } from './auth'

type AuthenticatedHandler = (
  req: NextApiRequest & { user: ReturnType<typeof verifyBearer> },
  res: NextApiResponse,
) => ReturnType<NextApiHandler>

export function withAuth(handler: AuthenticatedHandler): NextApiHandler {
  return async (req, res) => {
    let user: ReturnType<typeof verifyBearer>
    try {
      user = verifyBearer(req.headers.authorization)
    } catch (error) {
      if (error instanceof ApiError && error.statusCode === 401) {
        return res.status(401).json({ error: error.message })
      }
      throw error
    }
    return handler(Object.assign(req, { user }), res)
  }
}

// Compose: withRateLimit(withAuth(handler))
```

## Transaction via Supabase RPC

```typescript
const { data, error } = await supabase.rpc('create_market_with_position', {
  market_data: { id: marketData.id, status: marketData.status },
  position_data: { id: positionData.id },
})
if (error) throw error
```

The example uses text IDs and a text status. The position references the market created in the same transaction.

```sql
CREATE OR REPLACE FUNCTION create_market_with_position(
  market_data jsonb, position_data jsonb
) RETURNS jsonb LANGUAGE plpgsql AS $$
BEGIN
  INSERT INTO markets (id, status)
  VALUES (market_data->>'id', market_data->>'status');

  INSERT INTO positions (id, market_id)
  VALUES (position_data->>'id', market_data->>'id');
  RETURN jsonb_build_object('success', true);
END;
$$;
```
