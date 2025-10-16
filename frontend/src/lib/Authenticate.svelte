<script>
  import { get_nonce } from '../lib/api.js';
  import { verify } from '../lib/api.js';
  import bs58 from "bs58";

  let pubkey = '';
  let pubkey_logged = '';
  let nonce = '';
  let connected = false;
  let stage = 'input';

  async function connectPhantom() {
	  if (!window.solana || !window.solana.isPhantom) {
		  alert("Phantom Wallet not found!");
		  return
	  }

	  const resp = await window.solana.connect();
	  pubkey = resp.publicKey.toString();
	  connected = true;

	  if (connected) {
		  await handleSubmit();
	  }
  }

  async function signNonce() {
	  const encoded = new TextEncoder().encode(nonce);
	  const signed = await window.solana.signMessage(encoded, "utf8");
	  const signature = bs58.encode(signed.signature);

	  const verifyResp = await verify(pubkey, nonce, signature);
	  if (verifyResp.status === "verified") {
		  stage = 'verified';
	  } else if (verifyResp.status === "unauthorized") {
		  console.log("ERRRRRROUUUUUUU");
	  } else if (verifyResp.status === "bad_request") {
		  console.log("ERRRRRROUUUUUUU E BEMMMMMM");
	  }
  }

  async function handleSubmit() {
	  const res = await get_nonce(pubkey);

	  if (res.status === 'ok') {
		  nonce = res.nonce;
		  stage = 'nonce';
	  }
  }

  async function goBack() {
	  stage = 'input';
	  nonce = '';
	  pubkey = '';
  }
</script>

{#if stage === 'input'}

<div>
	<!--<input bind:value={pubkey} placeholder="Enter your Public Key" />-->
	<button onclick={ connectPhantom }>
		Register with Phantom
	</button>
</div>

{:else if stage === 'nonce'}

<div>
	<p>Your nonce: {nonce}</p>
	<p>Please sign this nonce with your wallet.</p>
	<button onclick={ signNonce }>
		Sign nonce	
	</button>
	<button onclick={goBack}>
		Go back
	</button>
</div>

{:else if stage === 'verified'}

<div>
	<p>Logged in sucefully!</p>
	<p>Your public key: {pubkey} </p>
</div>

{/if}

<style>
	div {
		display: flex;
		gap: 18px;
		flex-direction: column;
	}
	input {
		border-width: 0;
		padding: 2px;
		text-align: center;
	}
</style>
