export async function get_nonce(pubkey) {
  const res = await fetch("http://localhost:42069/auth/get_nonce", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ pubkey }),
  });
  return await res.json();
}

export async function verify(pubkey, nonce, signature) {
  const res = await fetch("http://localhost:42069/auth/verify", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({
      pubkey: pubkey,
      nonce: nonce,
      signature: signature,
    }),
  });
  return await res.json();
}
