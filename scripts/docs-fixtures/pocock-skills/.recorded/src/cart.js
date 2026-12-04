export function total(lines, discountPercent) {
  let subtotal = 0;
  for (const line of lines) {
    subtotal += line.priceCents * line.quantity;
  }
  const discount = Math.round((subtotal * discountPercent) / 100);
  return subtotal - discount;
}

export function shippingFee(cartTotalCents) {
  return cartTotalCents >= 5000 ? 0 : 499;
}
