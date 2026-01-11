<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { open } from "@tauri-apps/plugin-dialog";

  interface ConversionOptions {
    input_path: string;
    output_format: "html" | "pdf" | "docx";
    output_path?: string;
    template_path?: string;
    filters: string[];
    enable_toc: boolean;
    enable_citations: boolean;
    numbered_sections: boolean;
  }

  let selectedFile = $state<string | null>(null);
  let outputFormat = $state<"html" | "pdf" | "docx">("html");
  let enableToc = $state(false);
  let enableCitations = $state(false);
  let numberedSections = $state(false);
  let converting = $state(false);
  let conversionResult = $state<string | null>(null);
  let error = $state<string | null>(null);
  let isDragging = $state(false);

  async function selectFile() {
    try {
      const file = await open({
        multiple: false,
        filters: [
          {
            name: "Markdown",
            extensions: ["md", "markdown", "txt"],
          },
        ],
      });

      if (file) {
        selectedFile = file as string;
        error = null;
      }
    } catch (err) {
      error = `Failed to select file: ${err}`;
    }
  }

  async function convertDocument() {
    if (!selectedFile) {
      error = "Please select a file first";
      return;
    }

    converting = true;
    conversionResult = null;
    error = null;

    try {
      const options: ConversionOptions = {
        input_path: selectedFile,
        output_format: outputFormat,
        output_path: undefined, // Will generate output to stdout for HTML preview
        template_path: undefined,
        filters: [],
        enable_toc: enableToc,
        enable_citations: enableCitations,
        numbered_sections: numberedSections,
      };

      const result = await invoke<string>("convert_document", { options });
      conversionResult = result;
    } catch (err) {
      error = `Conversion failed: ${err}`;
    } finally {
      converting = false;
    }
  }

  function handleDragOver(event: DragEvent) {
    event.preventDefault();
    isDragging = true;
  }

  function handleDragLeave() {
    isDragging = false;
  }

  async function handleDrop(event: DragEvent) {
    event.preventDefault();
    isDragging = false;

    if (event.dataTransfer?.files && event.dataTransfer.files.length > 0) {
      const file = event.dataTransfer.files[0];
      if (file.name.endsWith('.md') || file.name.endsWith('.markdown') || file.name.endsWith('.txt')) {
        // @ts-ignore - File path is available in Tauri context
        selectedFile = file.path;
        error = null;
      } else {
        error = "Please drop a Markdown file (.md, .markdown, or .txt)";
      }
    }
  }
</script>

<div
  class="file-drop-zone"
  class:dragging={isDragging}
  ondragover={handleDragOver}
  ondragleave={handleDragLeave}
  ondrop={handleDrop}
  role="button"
  tabindex="0"
  onclick={selectFile}
  onkeypress={(e) => e.key === 'Enter' && selectFile()}
>
  {#if selectedFile}
    <div class="selected-file">
      <svg class="file-icon" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />
      </svg>
      <div class="file-info">
        <p class="file-name">{selectedFile.split(/[\\/]/).pop()}</p>
        <p class="file-path">{selectedFile}</p>
      </div>
    </div>
  {:else}
    <div class="drop-prompt">
      <svg class="upload-icon" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M7 16a4 4 0 01-.88-7.903A5 5 0 1115.9 6L16 6a5 5 0 011 9.9M15 13l-3-3m0 0l-3 3m3-3v12" />
      </svg>
      <p class="prompt-text">Drop a Markdown file here or click to browse</p>
      <p class="prompt-subtext">Supports .md, .markdown, and .txt files</p>
    </div>
  {/if}
</div>

<div class="conversion-options">
  <h3>Conversion Options</h3>
  
  <div class="option-group">
    <label for="format">Output Format:</label>
    <select id="format" bind:value={outputFormat}>
      <option value="html">HTML</option>
      <option value="pdf">PDF (requires LaTeX)</option>
      <option value="docx">DOCX (Word)</option>
    </select>
  </div>

  <div class="checkbox-group">
    <label>
      <input type="checkbox" bind:checked={enableToc} />
      <span>Table of Contents (--toc)</span>
    </label>
    
    <label>
      <input type="checkbox" bind:checked={enableCitations} />
      <span>Citations (--citeproc)</span>
    </label>
    
    <label>
      <input type="checkbox" bind:checked={numberedSections} />
      <span>Numbered Sections (-N)</span>
    </label>
  </div>

  <button
    class="convert-button"
    onclick={convertDocument}
    disabled={!selectedFile || converting}
  >
    {converting ? "Converting..." : "Convert Document"}
  </button>
</div>

{#if error}
  <div class="alert alert-error">
    <svg class="alert-icon" fill="currentColor" viewBox="0 0 20 20">
      <path fill-rule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zM8.707 7.293a1 1 0 00-1.414 1.414L8.586 10l-1.293 1.293a1 1 0 101.414 1.414L10 11.414l1.293 1.293a1 1 0 001.414-1.414L11.414 10l1.293-1.293a1 1 0 00-1.414-1.414L10 8.586 8.707 7.293z" clip-rule="evenodd" />
    </svg>
    <span>{error}</span>
  </div>
{/if}

{#if conversionResult}
  <div class="alert alert-success">
    <svg class="alert-icon" fill="currentColor" viewBox="0 0 20 20">
      <path fill-rule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zm3.707-9.293a1 1 0 00-1.414-1.414L9 10.586 7.707 9.293a1 1 0 00-1.414 1.414l2 2a1 1 0 001.414 0l4-4z" clip-rule="evenodd" />
    </svg>
    <span>{conversionResult}</span>
  </div>
{/if}

<style>
  .file-drop-zone {
    border: 2px dashed #cbd5e0;
    border-radius: 8px;
    padding: 3rem;
    text-align: center;
    cursor: pointer;
    transition: all 0.2s;
    background: #f7fafc;
  }

  .file-drop-zone:hover,
  .file-drop-zone.dragging {
    border-color: #4299e1;
    background: #ebf8ff;
  }

  .drop-prompt {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 1rem;
  }

  .upload-icon {
    width: 64px;
    height: 64px;
    color: #a0aec0;
  }

  .prompt-text {
    font-size: 1.125rem;
    font-weight: 500;
    color: #2d3748;
    margin: 0;
  }

  .prompt-subtext {
    font-size: 0.875rem;
    color: #718096;
    margin: 0;
  }

  .selected-file {
    display: flex;
    align-items: center;
    gap: 1rem;
    padding: 1rem;
    background: white;
    border-radius: 6px;
  }

  .file-icon {
    width: 48px;
    height: 48px;
    color: #4299e1;
    flex-shrink: 0;
  }

  .file-info {
    text-align: left;
    flex: 1;
    min-width: 0;
  }

  .file-name {
    font-weight: 600;
    color: #2d3748;
    margin: 0 0 0.25rem;
  }

  .file-path {
    font-size: 0.75rem;
    color: #718096;
    margin: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .conversion-options {
    margin-top: 2rem;
    padding: 1.5rem;
    background: white;
    border-radius: 8px;
    box-shadow: 0 1px 3px rgba(0, 0, 0, 0.1);
  }

  .conversion-options h3 {
    margin: 0 0 1.5rem;
    color: #2d3748;
    font-size: 1.25rem;
  }

  .option-group {
    margin-bottom: 1.5rem;
  }

  .option-group label {
    display: block;
    margin-bottom: 0.5rem;
    font-weight: 500;
    color: #4a5568;
  }

  .option-group select {
    width: 100%;
    padding: 0.5rem;
    border: 1px solid #cbd5e0;
    border-radius: 4px;
    font-size: 1rem;
  }

  .checkbox-group {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
    margin-bottom: 1.5rem;
  }

  .checkbox-group label {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    cursor: pointer;
  }

  .checkbox-group input[type="checkbox"] {
    width: 1.25rem;
    height: 1.25rem;
    cursor: pointer;
  }

  .checkbox-group span {
    color: #4a5568;
  }

  .convert-button {
    width: 100%;
    padding: 0.75rem 1.5rem;
    background: #4299e1;
    color: white;
    border: none;
    border-radius: 4px;
    font-size: 1rem;
    font-weight: 600;
    cursor: pointer;
    transition: background 0.2s;
  }

  .convert-button:hover:not(:disabled) {
    background: #3182ce;
  }

  .convert-button:disabled {
    background: #cbd5e0;
    cursor: not-allowed;
  }

  .alert {
    margin-top: 1rem;
    padding: 1rem;
    border-radius: 6px;
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }

  .alert-error {
    background: #fff5f5;
    color: #c53030;
    border: 1px solid #feb2b2;
  }

  .alert-success {
    background: #f0fff4;
    color: #2f855a;
    border: 1px solid #9ae6b4;
  }

  .alert-icon {
    width: 20px;
    height: 20px;
    flex-shrink: 0;
  }

  .alert span {
    flex: 1;
  }
</style>
