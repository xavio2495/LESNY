<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { open, save } from "@tauri-apps/plugin-dialog";

  interface ConversionOptions {
    input_path: string;
    output_format: "html" | "pdf" | "docx";
    output_path?: string;
    template_path?: string;
    filters: string[];
    enable_toc: boolean;
    enable_citations: boolean;
    numbered_sections: boolean;
    smart_typography: boolean;
    standalone: boolean;
    bibliography_path?: string;
    csl_path?: string;
    metadata_title?: string;
    metadata_author?: string;
  }

  interface TypstConversionOptions {
    input_path: string;
    output_path?: string;
    template_path?: string;
  }

  interface BatchResult {
    input_path: string;
    success: boolean;
    message: string;
  }

  interface QueueItem {
    path: string;
    name: string;
    status: "pending" | "processing" | "success" | "error";
    message?: string;
  }

  interface Template {
    name: string;
    template_type: "css" | "latex" | "typst";
    path: string;
  }

  let selectedFiles = $state<string[]>([]);
  let conversionQueue = $state<QueueItem[]>([]);
  let outputFormat = $state<"html" | "pdf" | "docx">("html");
  let pdfEngine = $state<"pandoc" | "typst">("pandoc");
  let enableToc = $state(false);
  let enableCitations = $state(false);
  let numberedSections = $state(false);
  let smartTypography = $state(false);
  let standalone = $state(false);
  let metadataTitle = $state("");
  let metadataAuthor = $state("");
  let bibliographyFile = $state<string>("");
  let cslFile = $state<string>("");
  let selectedTemplate = $state<string>("");
  let availableTemplates = $state<Template[]>([]);
  let converting = $state(false);
  let conversionResult = $state<string | null>(null);
  let htmlPreview = $state<string | null>(null);
  let commandPreview = $state<string | null>(null);
  let error = $state<string | null>(null);
  let isDragging = $state(false);

  // Load templates when output format changes
  async function loadTemplates() {
    if (outputFormat === "html") {
      try {
        const templates = await invoke<Template[]>("list_templates", {
          templateType: "css",
        });
        availableTemplates = templates;
      } catch (err) {
        console.error("Failed to load CSS templates:", err);
      }
    } else if (outputFormat === "pdf") {
      try {
        const templateType = pdfEngine === "typst" ? "typst" : "latex";
        const templates = await invoke<Template[]>("list_templates", {
          templateType,
        });
        availableTemplates = templates;
      } catch (err) {
        console.error("Failed to load LaTeX templates:", err);
      }
    }
  }

  $effect(() => {
    loadTemplates();
    selectedTemplate = ""; // Reset selection when format changes
  });

  async function selectFile() {
    try {
      const files = await open({
        multiple: true,
        filters: [
          {
            name: "Markdown",
            extensions: ["md", "markdown", "txt"],
          },
        ],
      });

      if (files && Array.isArray(files)) {
        selectedFiles = files as string[];
        conversionQueue = files.map(path => ({
          path,
          name: path.split(/[\\/]/).pop() || path,
          status: "pending" as const,
        }));
        error = null;
      } else if (files) {
        // Single file selected
        const filePath = files as string;
        selectedFiles = [filePath];
        conversionQueue = [{
          path: filePath,
          name: filePath.split(/[\\/]/).pop() || filePath,
          status: "pending" as const,
        }];
        error = null;
      }
    } catch (err) {
      error = `Failed to select file: ${err}`;
    }
  }

  async function selectBibliography() {
    try {
      const file = await open({
        filters: [{ name: "Bibliography", extensions: ["bib"] }],
      });
      if (file) {
        bibliographyFile = file as string;
      }
    } catch (err) {
      error = `Failed to select bibliography: ${err}`;
    }
  }

  async function selectCSL() {
    try {
      const file = await open({
        filters: [{ name: "CSL Style", extensions: ["csl"] }],
      });
      if (file) {
        cslFile = file as string;
      }
    } catch (err) {
      error = `Failed to select CSL file: ${err}`;
    }
  }

  async function convertDocument() {
    if (selectedFiles.length === 0) {
      error = "Please select files first";
      return;
    }

    converting = true;
    conversionResult = null;
    htmlPreview = null;
    error = null;

    try {
      // Single file conversion with preview support
      if (selectedFiles.length === 1) {
        const filePath = selectedFiles[0];
        let outputPath: string | undefined;

        // For PDF/DOCX, prompt for save location
        if (outputFormat === "pdf" || outputFormat === "docx") {
          const inputFileName = filePath.split(/[\\/]/).pop() || "output";
          const baseName = inputFileName.replace(/\.[^.]+$/, "");
          const extension = outputFormat;

          const savePath = await save({
            defaultPath: `${baseName}.${extension}`,
            filters: [
              {
                name: outputFormat.toUpperCase(),
                extensions: [extension],
              },
            ],
          });

          if (!savePath) {
            converting = false;
            return;
          }

          outputPath = savePath;
        }

        // Get template path if selected
        let templatePath: string | undefined;
        if (selectedTemplate) {
          try {
            const templateType = outputFormat === "html" ? "css" : (pdfEngine === "typst" ? "typst" : "latex");
            templatePath = await invoke<string>("get_template_path", {
              name: selectedTemplate,
              templateType,
            });
          } catch (err) {
            console.error("Failed to get template path:", err);
          }
        }

        // Use Typst for PDF if selected
        if (outputFormat === "pdf" && pdfEngine === "typst") {
          const typstOptions: TypstConversionOptions = {
            input_path: filePath,
            output_path: outputPath,
            template_path: templatePath,
          };

          conversionQueue[0].status = "processing";
          const result = await invoke<string>("convert_with_typst", { options: typstOptions });
          conversionResult = result;
          conversionQueue[0].status = "success";
          conversionQueue[0].message = result;
        } else {
          const options: ConversionOptions = {
            input_path: filePath,
            output_format: outputFormat,
            output_path: outputPath,
            template_path: templatePath,
            filters: [],
            enable_toc: enableToc,
            enable_citations: enableCitations,
            numbered_sections: numberedSections,
            smart_typography: smartTypography,
            standalone: standalone,
            bibliography_path: bibliographyFile || undefined,
            csl_path: cslFile || undefined,
            metadata_title: metadataTitle || undefined,
            metadata_author: metadataAuthor || undefined,
          };

          // Generate command preview
          try {
            commandPreview = await invoke<string>("preview_pandoc_command", { options });
          } catch (err) {
            console.error("Failed to generate command preview:", err);
          }

          conversionQueue[0].status = "processing";
          const result = await invoke<string>("convert_document", { options });

          // If HTML and no output path, result is the HTML content
          if (outputFormat === "html" && !outputPath) {
            htmlPreview = result;
            conversionResult = "HTML preview generated";
          } else {
            conversionResult = result;
          }

          conversionQueue[0].status = "success";
          conversionQueue[0].message = result;
        }
      } else {
        // Batch conversion - always save to files
        // Get template path if selected
        let templatePath: string | undefined;
        if (selectedTemplate) {
          try {
            const templateType = outputFormat === "html" ? "css" : (pdfEngine === "typst" ? "typst" : "latex");
            templatePath = await invoke<string>("get_template_path", {
              name: selectedTemplate,
              templateType,
            });
          } catch (err) {
            console.error("Failed to get template path:", err);
          }
        }

        // Use Typst batch conversion for PDF if selected
        if (outputFormat === "pdf" && pdfEngine === "typst") {
          const typstOptionsList: TypstConversionOptions[] = [];

          for (const filePath of selectedFiles) {
            const inputFileName = filePath.split(/[\\/]/).pop() || "output";
            const baseName = inputFileName.replace(/\.[^.]+$/, "");

            // Auto-generate output path in same directory
            const dirPath = filePath.substring(0, filePath.lastIndexOf(/[\\/]/.exec(filePath)?.[0] || '/'));
            const outputPath = `${dirPath}/${baseName}.pdf`;

            typstOptionsList.push({
              input_path: filePath,
              output_path: outputPath,
              template_path: templatePath,
            });
          }

          // Update all to processing
          conversionQueue.forEach(item => item.status = "processing");

          const results = await invoke<BatchResult[]>("convert_batch_typst", { conversions: typstOptionsList });

          // Update queue with results
          results.forEach((result, index) => {
            if (conversionQueue[index]) {
              conversionQueue[index].status = result.success ? "success" : "error";
              conversionQueue[index].message = result.message;
            }
          });

          conversionResult = `Batch conversion completed: ${results.filter(r => r.success).length}/${results.length} successful`;
        } else {
          const optionsList: ConversionOptions[] = [];

          for (const filePath of selectedFiles) {
            const inputFileName = filePath.split(/[\\/]/).pop() || "output";
            const baseName = inputFileName.replace(/\.[^.]+$/, "");
            const extension = outputFormat;

            // Auto-generate output path in same directory
            const dirPath = filePath.substring(0, filePath.lastIndexOf(/[\\/]/.exec(filePath)?.[0] || '/'));
            const outputPath = `${dirPath}/${baseName}.${extension}`;

            optionsList.push({
              input_path: filePath,
              output_format: outputFormat,
              output_path: outputPath,
              template_path: templatePath,
              filters: [],
              enable_toc: enableToc,
              enable_citations: enableCitations,
              numbered_sections: numberedSections,
              smart_typography: smartTypography,
              standalone: standalone,
              bibliography_path: bibliographyFile || undefined,
              csl_path: cslFile || undefined,
              metadata_title: metadataTitle || undefined,
              metadata_author: metadataAuthor || undefined,
            });
          }

          // Update all to processing
          conversionQueue.forEach(item => item.status = "processing");

          const results = await invoke<BatchResult[]>("convert_batch", { optionsList });

          // Update queue with results
          results.forEach((result, index) => {
            conversionQueue[index].status = result.success ? "success" : "error";
            conversionQueue[index].message = result.message;
          });

          const successCount = results.filter(r => r.success).length;
          conversionResult = `Batch conversion complete: ${successCount}/${results.length} successful`;
        }
      }
    } catch (err) {
      error = `Conversion failed: ${err}`;
      if (conversionQueue.length > 0) {
        conversionQueue.forEach(item => {
          if (item.status === "processing") {
            item.status = "error";
            item.message = String(err);
          }
        });
      }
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
      const droppedFiles: string[] = [];
      
      for (let i = 0; i < event.dataTransfer.files.length; i++) {
        const file = event.dataTransfer.files[i];
        if (file.name.endsWith('.md') || file.name.endsWith('.markdown') || file.name.endsWith('.txt')) {
          // @ts-ignore - File path is available in Tauri context
          droppedFiles.push(file.path);
        }
      }

      if (droppedFiles.length > 0) {
        selectedFiles = droppedFiles;
        conversionQueue = droppedFiles.map(path => ({
          path,
          name: path.split(/[\\/]/).pop() || path,
          status: "pending" as const,
        }));
        error = null;
      } else {
        error = "Please drop Markdown files (.md, .markdown, or .txt)";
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
  {#if selectedFiles.length > 0}
    <div class="selected-files">
      <svg class="files-icon" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />
      </svg>
      <div class="files-info">
        <p class="files-count">{selectedFiles.length} file{selectedFiles.length !== 1 ? 's' : ''} selected</p>
        <p class="files-hint">Click to change selection</p>
      </div>
    </div>
  {:else}
    <div class="drop-prompt">
      <svg class="upload-icon" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M7 16a4 4 0 01-.88-7.903A5 5 0 1115.9 6L16 6a5 5 0 011 9.9M15 13l-3-3m0 0l-3 3m3-3v12" />
      </svg>
      <p class="prompt-text">Drop Markdown files here or click to browse</p>
      <p class="prompt-subtext">Supports .md, .markdown, and .txt files • Multiple files supported</p>
    </div>
  {/if}
</div>

{#if conversionQueue.length > 0}
  <div class="conversion-queue">
    <h3>Conversion Queue ({conversionQueue.length} file{conversionQueue.length !== 1 ? 's' : ''})</h3>
    <div class="queue-list">
      {#each conversionQueue as item}
        <div class="queue-item" class:success={item.status === 'success'} class:error={item.status === 'error'} class:processing={item.status === 'processing'}>
          <div class="queue-item-header">
            <span class="queue-item-name">{item.name}</span>
            <span class="queue-item-status">
              {#if item.status === 'pending'}
                <svg class="status-icon" fill="currentColor" viewBox="0 0 20 20">
                  <path fill-rule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zm1-12a1 1 0 10-2 0v4a1 1 0 00.293.707l2.828 2.829a1 1 0 101.415-1.415L11 9.586V6z" clip-rule="evenodd" />
                </svg>
              {:else if item.status === 'processing'}
                <svg class="status-icon animate-spin" fill="none" viewBox="0 0 24 24">
                  <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle>
                  <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>
                </svg>
              {:else if item.status === 'success'}
                <svg class="status-icon" fill="currentColor" viewBox="0 0 20 20">
                  <path fill-rule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zm3.707-9.293a1 1 0 00-1.414-1.414L9 10.586 7.707 9.293a1 1 0 00-1.414 1.414l2 2a1 1 0 001.414 0l4-4z" clip-rule="evenodd" />
                </svg>
              {:else if item.status === 'error'}
                <svg class="status-icon" fill="currentColor" viewBox="0 0 20 20">
                  <path fill-rule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zM8.707 7.293a1 1 0 00-1.414 1.414L8.586 10l-1.293 1.293a1 1 0 101.414 1.414L10 11.414l1.293 1.293a1 1 0 001.414-1.414L11.414 10l1.293-1.293a1 1 0 00-1.414-1.414L10 8.586 8.707 7.293z" clip-rule="evenodd" />
                </svg>
              {/if}
            </span>
          </div>
          {#if item.message}
            <p class="queue-item-message">{item.message}</p>
          {/if}
        </div>
      {/each}
    </div>
  </div>
{/if}

<div class="conversion-options">
  <h3>Conversion Options</h3>
  
  <div class="option-group">
    <label for="format">Output Format:</label>
    <select id="format" bind:value={outputFormat}>
      <option value="html">HTML</option>
      <option value="pdf">PDF</option>
      <option value="docx">DOCX (Word)</option>
    </select>
  </div>

  {#if outputFormat === "pdf"}
    <div class="option-group">
      <label for="pdfEngine">PDF Engine:</label>
      <select id="pdfEngine" bind:value={pdfEngine}>
        <option value="pandoc">Pandoc (requires LaTeX)</option>
        <option value="typst">Typst (native, faster)</option>
      </select>
    </div>
  {/if}

  {#if (outputFormat === "html" || outputFormat === "pdf") && availableTemplates.length > 0}
    <div class="option-group">
      <label for="template">Template (optional):</label>
      <select id="template" bind:value={selectedTemplate}>
        <option value="">None (default styling)</option>
        {#each availableTemplates as template}
          <option value={template.name}>{template.name}</option>
        {/each}
      </select>
    </div>
  {/if}

  {#if outputFormat !== "pdf" || pdfEngine === "pandoc"}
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

      <label>
        <input type="checkbox" bind:checked={smartTypography} />
        <span>Smart Typography (--smart)</span>
      </label>

      <label>
        <input type="checkbox" bind:checked={standalone} />
        <span>Standalone Mode (-s)</span>
      </label>
    </div>

    {#if enableCitations}
      <div class="option-group">
        <label for="bibliography">Bibliography File (.bib):</label>
        <div class="file-input-group">
          <input type="text" id="bibliography" value={bibliographyFile} readonly placeholder="No file selected" />
          <button type="button" onclick={selectBibliography} class="file-button">Browse</button>
        </div>
      </div>

      <div class="option-group">
        <label for="csl">CSL Style (.csl) - optional:</label>
        <div class="file-input-group">
          <input type="text" id="csl" value={cslFile} readonly placeholder="No file selected" />
          <button type="button" onclick={selectCSL} class="file-button">Browse</button>
        </div>
      </div>
    {/if}

    <div class="option-group">
      <label for="title">Document Title (optional):</label>
      <input type="text" id="title" bind:value={metadataTitle} placeholder="Enter title" />
    </div>

    <div class="option-group">
      <label for="author">Author Name (optional):</label>
      <input type="text" id="author" bind:value={metadataAuthor} placeholder="Enter author" />
    </div>
  {/if}

  <button
    class="convert-button"
    onclick={convertDocument}
    disabled={selectedFiles.length === 0 || converting}
  >
    {converting ? "Converting..." : `Convert ${selectedFiles.length} File${selectedFiles.length !== 1 ? 's' : ''}`}
  </button>

  {#if commandPreview}
    <div class="command-preview">
      <div class="command-header">
        <span class="command-title">Command Preview:</span>
        <button type="button" class="copy-button" onclick={() => navigator.clipboard.writeText(commandPreview || "")}>
          <svg fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M8 16H6a2 2 0 01-2-2V6a2 2 0 012-2h8a2 2 0 012 2v2m-6 12h8a2 2 0 002-2v-8a2 2 0 00-2-2h-8a2 2 0 00-2 2v8a2 2 0 002 2z" />
          </svg>
          Copy
        </button>
      </div>
      <code class="command-text">{commandPreview}</code>
    </div>
  {/if}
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

{#if htmlPreview}
  <div class="preview-container">
    <div class="preview-header">
      <h3>HTML Preview</h3>
      <button class="preview-close" onclick={() => htmlPreview = null} aria-label="Close preview">
        <svg fill="currentColor" viewBox="0 0 20 20">
          <path fill-rule="evenodd" d="M4.293 4.293a1 1 0 011.414 0L10 8.586l4.293-4.293a1 1 0 111.414 1.414L11.414 10l4.293 4.293a1 1 0 01-1.414 1.414L10 11.414l-4.293 4.293a1 1 0 01-1.414-1.414L8.586 10 4.293 5.707a1 1 0 010-1.414z" clip-rule="evenodd" />
        </svg>
      </button>
    </div>
    <div class="preview-content">
      {@html htmlPreview}
    </div>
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

  .selected-files {
    display: flex;
    align-items: center;
    gap: 1rem;
    padding: 1.5rem;
    background: white;
    border-radius: 6px;
  }

  .files-icon {
    width: 48px;
    height: 48px;
    color: #4299e1;
    flex-shrink: 0;
  }

  .files-info {
    text-align: left;
  }

  .files-count {
    font-weight: 600;
    font-size: 1.125rem;
    color: #2d3748;
    margin: 0 0 0.25rem;
  }

  .files-hint {
    font-size: 0.875rem;
    color: #718096;
    margin: 0;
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

  .preview-container {
    margin-top: 2rem;
    border: 1px solid #e2e8f0;
    border-radius: 8px;
    overflow: hidden;
    background: white;
  }

  .preview-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 1rem 1.5rem;
    background: #f7fafc;
    border-bottom: 1px solid #e2e8f0;
  }

  .preview-header h3 {
    margin: 0;
    font-size: 1rem;
    font-weight: 600;
    color: #2d3748;
  }

  .preview-close {
    background: none;
    border: none;
    cursor: pointer;
    padding: 0.25rem;
    color: #718096;
    transition: color 0.2s;
  }

  .preview-close:hover {
    color: #2d3748;
  }

  .preview-close svg {
    width: 20px;
    height: 20px;
  }

  .preview-content {
    padding: 2rem;
    max-height: 600px;
    overflow-y: auto;
    line-height: 1.6;
  }

  .preview-content :global(h1),
  .preview-content :global(h2),
  .preview-content :global(h3),
  .preview-content :global(h4),
  .preview-content :global(h5),
  .preview-content :global(h6) {
    margin-top: 1.5rem;
    margin-bottom: 0.75rem;
    font-weight: 600;
    color: #2d3748;
  }

  .preview-content :global(p) {
    margin-bottom: 1rem;
  }

  .preview-content :global(code) {
    background: #f7fafc;
    padding: 0.2rem 0.4rem;
    border-radius: 3px;
    font-size: 0.875rem;
  }

  .preview-content :global(pre) {
    background: #2d3748;
    color: #f7fafc;
    padding: 1rem;
    border-radius: 6px;
    overflow-x: auto;
    margin-bottom: 1rem;
  }

  .preview-content :global(pre code) {
    background: none;
    padding: 0;
  }

  .preview-content :global(ul),
  .preview-content :global(ol) {
    margin-bottom: 1rem;
    padding-left: 2rem;
  }

  .preview-content :global(blockquote) {
    border-left: 4px solid #4299e1;
    padding-left: 1rem;
    margin-left: 0;
    color: #4a5568;
    font-style: italic;
  }

  .conversion-queue {
    margin-top: 2rem;
    padding: 1.5rem;
    background: white;
    border-radius: 8px;
    box-shadow: 0 1px 3px rgba(0, 0, 0, 0.1);
  }

  .conversion-queue h3 {
    margin: 0 0 1rem;
    color: #2d3748;
    font-size: 1.125rem;
    font-weight: 600;
  }

  .queue-list {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
  }

  .queue-item {
    padding: 0.75rem 1rem;
    background: #f7fafc;
    border-radius: 6px;
    border-left: 3px solid #cbd5e0;
  }

  .queue-item.pending {
    border-left-color: #a0aec0;
  }

  .queue-item.processing {
    border-left-color: #4299e1;
    background: #ebf8ff;
  }

  .queue-item.success {
    border-left-color: #48bb78;
    background: #f0fff4;
  }

  .queue-item.error {
    border-left-color: #f56565;
    background: #fff5f5;
  }

  .queue-item-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 1rem;
  }

  .queue-item-name {
    font-weight: 500;
    color: #2d3748;
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .queue-item-status {
    display: flex;
    align-items: center;
  }

  .status-icon {
    width: 20px;
    height: 20px;
  }

  .queue-item.processing .status-icon {
    color: #4299e1;
  }

  .queue-item.success .status-icon {
    color: #48bb78;
  }

  .queue-item.error .status-icon {
    color: #f56565;
  }

  .queue-item-message {
    margin: 0.5rem 0 0;
    font-size: 0.875rem;
    color: #4a5568;
  }

  .queue-item.error .queue-item-message {
    color: #c53030;
  }

  .queue-item.success .queue-item-message {
    color: #2f855a;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  .animate-spin {
    animation: spin 1s linear infinite;
  }

  .file-input-group {
    display: flex;
    gap: 0.5rem;
  }

  .file-input-group input {
    flex: 1;
    padding: 0.5rem;
    border: 1px solid #e2e8f0;
    border-radius: 4px;
    font-size: 0.875rem;
  }

  .file-button {
    padding: 0.5rem 1rem;
    background: #4299e1;
    color: white;
    border: none;
    border-radius: 4px;
    font-size: 0.875rem;
    cursor: pointer;
    transition: background 0.2s;
  }

  .file-button:hover {
    background: #3182ce;
  }

  .command-preview {
    margin-top: 1rem;
    padding: 1rem;
    background: #1a202c;
    border-radius: 6px;
    font-family: 'Monaco', 'Courier New', monospace;
  }

  .command-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 0.5rem;
  }

  .command-title {
    font-size: 0.75rem;
    color: #a0aec0;
    text-transform: uppercase;
    font-weight: 600;
  }

  .copy-button {
    display: flex;
    align-items: center;
    gap: 0.25rem;
    padding: 0.25rem 0.5rem;
    background: #2d3748;
    color: #e2e8f0;
    border: none;
    border-radius: 4px;
    font-size: 0.75rem;
    cursor: pointer;
    transition: background 0.2s;
  }

  .copy-button:hover {
    background: #4a5568;
  }

  .copy-button svg {
    width: 14px;
    height: 14px;
  }

  .command-text {
    display: block;
    color: #68d391;
    font-size: 0.875rem;
    white-space: pre-wrap;
    word-break: break-all;
  }

</style>
