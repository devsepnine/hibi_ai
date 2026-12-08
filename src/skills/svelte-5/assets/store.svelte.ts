// Create one cart per layout instance and share it with descendants via context.
//   const cart = createCart()
//   cart.add({ id: 'abc', name: 'Coffee', qty: 1, unitPrice: 4 })

export type CartItem = {
  id: string
  name: string
  qty: number
  unitPrice: number
}

export const cartKey = Symbol('cart')

export function createCart() {
  let items = $state<CartItem[]>([])
  const count = $derived(items.reduce((n, it) => n + it.qty, 0))
  const total = $derived(items.reduce((n, it) => n + it.qty * it.unitPrice, 0))
  const isEmpty = $derived(items.length === 0)

  return {
    get items() {
      return items
    },
    get count() {
      return count
    },
    get total() {
      return total
    },
    get isEmpty() {
      return isEmpty
    },

    /** Add an item; merges qty if the same id is already in the cart. */
    add(next: CartItem): void {
      const existing = items.find((it) => it.id === next.id)
      if (existing) {
        existing.qty += next.qty
        return
      }
      items.push(next)
    },

    /** Set qty absolutely; removes the item if qty <= 0. */
    setQty(id: string, qty: number): void {
      const existing = items.find((it) => it.id === id)
      if (!existing) return
      if (qty <= 0) {
        items = items.filter((it) => it.id !== id)
        return
      }
      existing.qty = qty
    },

    /** Remove a single line by id. Safe to call when id is unknown. */
    remove(id: string): void {
      items = items.filter((it) => it.id !== id)
    },

    /** Wipe the cart — usually on successful checkout. */
    clear(): void {
      items = []
    },
  }
}
