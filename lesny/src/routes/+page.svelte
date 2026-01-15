<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import FileDrop from "$lib/components/FileDrop.svelte";
  import TemplateManager from "$lib/components/TemplateManager.svelte";

  let pandocVersion = $state<string | null>(null);
  let pandocError = $state<string | null>(null);
  let typstVersion = $state<string | null>(null);
  let typstError = $state<string | null>(null);
  let showTemplates = $state(false);

  async function checkPandoc() {
    try {
      const version = await invoke<string>("check_pandoc");
      pandocVersion = version;
      pandocError = null;
    } catch (err) {
      pandocError = String(err);
      pandocVersion = null;
    }
  }

  async function checkTypst() {
    try {
      const version = await invoke<string>("check_typst");
      typstVersion = version;
      typstError = null;
    } catch (err) {
      typstError = String(err);
      typstVersion = null;
    }
  }

  // Check Pandoc and Typst on component mount
  checkPandoc();
  checkTypst();
</script>

<main class="min-h-screen bg-gray-50 p-8">
  <div class="max-w-4xl mx-auto">
    <header class="text-center mb-8">
      <h1 class="text-4xl font-bold text-gray-800 mb-2">LESNY</h1>
      <p class="text-xl text-gray-600">Pandoc GUI for Academia</p>
      
      <div class="mt-4 flex justify-center items-center gap-4">
        {#if pandocVersion}
          <div class="inline-flex items-center gap-2 px-4 py-2 bg-green-100 text-green-800 rounded-lg">
            <svg class="w-5 h-5" fill="currentColor" viewBox="0 0 20 20">
              <path fill-rule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zm3.707-9.293a1 1 0 00-1.414-1.414L9 10.586 7.707 9.293a1 1 0 00-1.414 1.414l2 2a1 1 0 001.414 0l4-4z" clip-rule="evenodd" />
            </svg>
            <span class="text-sm">{pandocVersion}</span>
          </div>
        {:else if pandocError}
          <div class="inline-flex items-center gap-2 px-4 py-2 bg-red-100 text-red-800 rounded-lg">
            <svg class="w-5 h-5" fill="currentColor" viewBox="0 0 20 20">
              <path fill-rule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zM8.707 7.293a1 1 0 00-1.414 1.414L8.586 10l-1.293 1.293a1 1 0 101.414 1.414L10 11.414l1.293 1.293a1 1 0 001.414-1.414L11.414 10l1.293-1.293a1 1 0 00-1.414-1.414L10 8.586 8.707 7.293z" clip-rule="evenodd" />
            </svg>
            <span class="text-sm">{pandocError}</span>
          </div>
        {:else}
          <div class="inline-flex items-center gap-2 px-4 py-2 bg-gray-200 text-gray-700 rounded-lg">
            <span class="text-sm">Checking Pandoc...</span>
          </div>
        {/if}

        {#if typstVersion}
          <div class="inline-flex items-center gap-2 px-4 py-2 bg-purple-100 text-purple-800 rounded-lg">
            <svg class="w-5 h-5" fill="currentColor" viewBox="0 0 20 20">
              <path fill-rule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zm3.707-9.293a1 1 0 00-1.414-1.414L9 10.586 7.707 9.293a1 1 0 00-1.414 1.414l2 2a1 1 0 001.414 0l4-4z" clip-rule="evenodd" />
            </svg>
            <span class="text-sm">{typstVersion}</span>
          </div>
        {:else if typstError}
          <div class="inline-flex items-center gap-2 px-4 py-2 bg-yellow-100 text-yellow-800 rounded-lg">
            <svg class="w-5 h-5" fill="currentColor" viewBox="0 0 20 20">
              <path fill-rule="evenodd" d="M8.257 3.099c.765-1.36 2.722-1.36 3.486 0l5.58 9.92c.75 1.334-.213 2.98-1.742 2.98H4.42c-1.53 0-2.493-1.646-1.743-2.98l5.58-9.92zM11 13a1 1 0 11-2 0 1 1 0 012 0zm-1-8a1 1 0 00-1 1v3a1 1 0 002 0V6a1 1 0 00-1-1z" clip-rule="evenodd" />
            </svg>
            <span class="text-sm">Typst not installed (optional)</span>
          </div>
        {:else}
          <div class="inline-flex items-center gap-2 px-4 py-2 bg-gray-200 text-gray-700 rounded-lg">
            <span class="text-sm">Checking Typst...</span>
          </div>
        {/if}
        
        <button
          class="inline-flex items-center gap-2 px-4 py-2 bg-blue-600 text-white rounded-lg hover:bg-blue-700 transition"
          onclick={() => showTemplates = !showTemplates}
        >
          <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M7 21h10a2 2 0 002-2V9.414a1 1 0 00-.293-.707l-5.414-5.414A1 1 0 0012.586 3H7a2 2 0 00-2 2v14a2 2 0 002 2z" />
          </svg>
          <span class="text-sm">{showTemplates ? 'Hide' : 'Manage'} Templates</span>
        </button>
      </div>
    </header>

    {#if showTemplates}
      <TemplateManager />
      <div class="mt-8"></div>
    {/if}

    <FileDrop />

    <footer class="text-center mt-8 text-gray-600 text-sm">
      <p>Built with Tauri + SvelteKit + Rust</p>
      <p class="mt-2">
        <a href="https://pandoc.org" target="_blank" class="text-blue-600 hover:underline">
          Learn more about Pandoc
        </a>
      </p>
    </footer>
  </div>
</main>

<style>
  /* Main styles are in app.css via Tailwind */
</style>
