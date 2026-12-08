type CheckoutState = {
  permissions: { canPay: boolean };
};

export async function openOrderDetail(payButton: HTMLButtonElement) {
  const response = await fetch('/example/checkout');
  const state: CheckoutState = await response.json();
  payButton.hidden = false;
  payButton.disabled = !state.permissions.canPay;
}
