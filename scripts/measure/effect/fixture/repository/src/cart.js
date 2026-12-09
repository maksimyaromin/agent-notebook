export const MAX_ITEMS = 50;

export function createCart() {
  return { items: [] };
}

export function addItem(cart, sku, priceCents) {
  if (cart.items.length >= MAX_ITEMS) {
    throw new Error("The cart is full.");
  }
  cart.items.push({ sku, priceCents });
}

export function subtotalCents(cart) {
  return cart.items.reduce((sum, item) => sum + item.priceCents, 0);
}
