<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { open, save } from "@tauri-apps/plugin-dialog";

  interface ConversionOptions {
    input_path: string;
    output_format: "html" | "pdf" | "docx" | "latex" | "markdown" | "gfm" | "commonmark" | "rtf" | "odt" | "epub" | "epub3" | "asciidoc" | "rst" | "org" | "mediawiki" | "textile" | "plain" | "pptx" | "beamer" | "revealjs" | "dzslides" | "context" | "man";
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
    outputFormat: typeof outputFormat;
    options: Omit<ConversionOptions, 'input_path' | 'output_format'>;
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
  let outputFormat = $state<"html" | "pdf" | "docx" | "latex" | "markdown" | "gfm" | "commonmark" | "rtf" | "odt" | "epub" | "epub3" | "asciidoc" | "rst" | "org" | "mediawiki" | "textile" | "plain" | "pptx" | "beamer" | "revealjs" | "dzslides" | "context" | "man">("html");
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

  // Live preview state
  let showPreview = $state(true);
  let previewHtml = $state<string[]>([]);
  let currentPreviewIndex = $state(0);
  let previewLoading = $state(false);
  let isGeneratingPreview = $state(false);
  let previewError = $state<string | null>(null);
  let previewDebounceTimer: number | null = null;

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

  function addToQueue() {
    if (selectedFiles.length === 0) {
      error = "Please select files first";
      return;
    }

    // Get template path if selected
    let templatePath: string | undefined;
    if (selectedTemplate) {
      // Template path will be resolved during conversion
      templatePath = selectedTemplate;
    }

    const newItems: QueueItem[] = selectedFiles.map(path => ({
      path,
      name: path.split(/[\\/]/).pop() || path,
      outputFormat,
      options: {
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
      },
      status: "pending" as const,
    }));

    conversionQueue = [...conversionQueue, ...newItems];
    selectedFiles = [];
    error = null;
  }

  function removeFromQueue(index: number) {
    conversionQueue = conversionQueue.filter((_, i) => i !== index);
  }

  // Generate preview for all selected files
  async function generatePreviews() {
    if (selectedFiles.length === 0) {
      previewHtml = [];
      previewError = null;
      return;
    }

    previewLoading = true;
    previewError = null;

    try {
      const previews: string[] = [];

      for (const filePath of selectedFiles) {
        try {
          // Build options for preview (always HTML output for universal preview)
          let templatePath: string | undefined;
          if (selectedTemplate && outputFormat === "html") {
            // Resolve template path for HTML previews
            const templates = await invoke<Template[]>("list_templates", {
              templateType: "css",
            });
            const template = templates.find((t) => t.name === selectedTemplate);
            templatePath = template?.path;
          }

          const options: ConversionOptions = {
            input_path: filePath,
            output_format: "html", // Always preview as HTML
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

          const html = await invoke<string>("generate_preview", { options });
          previews.push(html);
        } catch (err) {
          console.error(`Failed to generate preview for ${filePath}:`, err);
          previews.push(`<div class="preview-error">
            <h3>Preview Error</h3>
            <p>${String(err)}</p>
          </div>`);
        }
      }

      previewHtml = previews;
      currentPreviewIndex = 0;
    } catch (err) {
      previewError = err instanceof Error ? err.message : String(err);
    } finally {
      previewLoading = false;
    }
  }

  // Debounced preview generation
  function schedulePreviewUpdate() {
    if (previewDebounceTimer !== null) {
      clearTimeout(previewDebounceTimer);
    }
    previewDebounceTimer = setTimeout(() => {
      generatePreviews();
    }, 300) as unknown as number;
  }

  // Manual refresh preview
  function refreshPreview() {
    generatePreviews();
  }

  // Navigate carousel
  function nextPreview() {
    if (currentPreviewIndex < previewHtml.length - 1) {
      currentPreviewIndex++;
    }
  }

  function previousPreview() {
    if (currentPreviewIndex > 0) {
      currentPreviewIndex--;
    }
  }

  // Auto-update preview when options change
  $effect(() => {
    if (selectedFiles.length > 0 && showPreview) {
      schedulePreviewUpdate();
    }
  });

  async function selectFile() {
    try {
      const files = await open({
        multiple: true,
        filters: [
          {
            name: "All Supported Formats",
            extensions: [
              "md", "markdown", "txt",
              "html", "htm",
              "tex", "latex",
              "rst",
              "org",
              "docx",
              "odt",
              "epub",
              "textile",
              "mediawiki",
              "wiki",
              "asciidoc",
              "adoc",
              "rtf",
              "docbook",
              "opml",
              "man",
              "fb2",
              "ipynb",
              "t2t",
              "csv",
              "tsv"
            ],
          },
          {
            name: "Markdown",
            extensions: ["md", "markdown", "txt"],
          },
          {
            name: "HTML",
            extensions: ["html", "htm"],
          },
          {
            name: "LaTeX",
            extensions: ["tex", "latex"],
          },
          {
            name: "Word Documents",
            extensions: ["docx"],
          },
          {
            name: "OpenDocument",
            extensions: ["odt"],
          },
          {
            name: "EPUB",
            extensions: ["epub"],
          },
          {
            name: "Other Formats",
            extensions: ["rst", "org", "textile", "mediawiki", "wiki", "asciidoc", "adoc", "rtf", "docbook", "opml", "man", "fb2", "ipynb", "t2t", "csv", "tsv"],
          },
        ],
      });

      if (files && Array.isArray(files)) {
        selectedFiles = files as string[];
        error = null;
      } else if (files) {
        // Single file selected
        selectedFiles = [files as string];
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

  function getFileExtension(format: typeof outputFormat): string {
    const extensionMap: Record<typeof outputFormat, string> = {
      html: "html",
      pdf: "pdf",
      docx: "docx",
      latex: "tex",
      markdown: "md",
      gfm: "md",
      commonmark: "md",
      rtf: "rtf",
      odt: "odt",
      epub: "epub",
      epub3: "epub",
      asciidoc: "asciidoc",
      rst: "rst",
      org: "org",
      mediawiki: "mediawiki",
      textile: "textile",
      plain: "txt",
      pptx: "pptx",
      beamer: "tex",
      revealjs: "html",
      dzslides: "html",
      context: "tex",
      man: "1",
    };
    return extensionMap[format] || format;
  }

  async function convertDocument() {
    if (conversionQueue.length === 0) {
      error = "No files in conversion queue";
      return;
    }

    converting = true;
    conversionResult = null;
    htmlPreview = null;
    commandPreview = null;
    error = null;

    try {
      // Process all items in queue
      for (let i = 0; i < conversionQueue.length; i++) {
        const item = conversionQueue[i];
        
        if (item.status !== "pending") continue;

        const filePath = item.path;
        const itemOutputFormat = item.outputFormat;
        let outputPath: string | undefined;

        // For non-HTML formats, determine output path
        if (itemOutputFormat !== "html") {
          const inputFileName = filePath.split(/[\\/]/).pop() || "output";
          const baseName = inputFileName.replace(/\.[^.]+$/, "");
          const extension = getFileExtension(itemOutputFormat);

          // For single file, prompt for save location; for batch, auto-save
          if (conversionQueue.length === 1) {
            const savePath = await save({
              defaultPath: `${baseName}.${extension}`,
              filters: [
                {
                  name: itemOutputFormat.toUpperCase(),
                  extensions: [extension],
                },
              ],
            });

            if (!savePath) {
              converting = false;
              return;
            }

            outputPath = savePath;
          } else {
            // Auto-generate output path in same directory
            const dirPath = filePath.substring(0, filePath.lastIndexOf(/[\\/]/.exec(filePath)?.[0] || '/'));
            outputPath = `${dirPath}/${baseName}.${extension}`;
          }
        }

        // Get template path if selected
        let templatePath: string | undefined;
        if (item.options.template_path) {
          try {
            const templateType = itemOutputFormat === "html" ? "css" : (pdfEngine === "typst" ? "typst" : "latex");
            templatePath = await invoke<string>("get_template_path", {
              name: item.options.template_path,
              templateType,
            });
          } catch (err) {
            console.error("Failed to get template path:", err);
          }
        }

        // Use Typst for PDF if selected
        if (itemOutputFormat === "pdf" && pdfEngine === "typst") {
          const typstOptions: TypstConversionOptions = {
            input_path: filePath,
            output_path: outputPath,
            template_path: templatePath,
          };

          conversionQueue[i].status = "processing";
          const result = await invoke<string>("convert_with_typst", { options: typstOptions });
          conversionQueue[i].status = "success";
          conversionQueue[i].message = result;

          if (i === 0) conversionResult = result;
        } else {
          const options: ConversionOptions = {
            input_path: filePath,
            output_format: itemOutputFormat,
            output_path: outputPath,
            template_path: templatePath,
            ...item.options,
          };

          // Generate command preview for first item
          if (i === 0) {
            try {
              commandPreview = await invoke<string>("preview_pandoc_command", { options });
            } catch (err) {
              console.error("Failed to generate command preview:", err);
            }
          }

          conversionQueue[i].status = "processing";
          const result = await invoke<string>("convert_document", { options });

          // If HTML and no output path, result is the HTML content
          if (itemOutputFormat === "html" && !outputPath && i === 0) {
            htmlPreview = result;
            conversionResult = "HTML preview generated";
          } else {
            if (i === 0) conversionResult = result;
          }

          conversionQueue[i].status = "success";
          conversionQueue[i].message = result;
        }
      }

      const successCount = conversionQueue.filter(item => item.status === "success").length;
      if (conversionQueue.length > 1) {
        conversionResult = `Batch conversion completed: ${successCount}/${conversionQueue.length} successful`;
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
      const supportedExtensions = [
        '.md', '.markdown', '.txt',
        '.html', '.htm',
        '.tex', '.latex',
        '.rst',
        '.org',
        '.docx',
        '.odt',
        '.epub',
        '.textile',
        '.mediawiki', '.wiki',
        '.asciidoc', '.adoc',
        '.rtf',
        '.docbook',
        '.opml',
        '.man',
        '.fb2',
        '.ipynb',
        '.t2t',
        '.csv', '.tsv'
      ];
      
      for (let i = 0; i < event.dataTransfer.files.length; i++) {
        const file = event.dataTransfer.files[i];
        const fileName = file.name.toLowerCase();
        if (supportedExtensions.some(ext => fileName.endsWith(ext))) {
          // @ts-ignore - File path is available in Tauri context
          droppedFiles.push(file.path);
        }
      }

      if (droppedFiles.length > 0) {
        selectedFiles = droppedFiles;
        error = null;
      } else {
        error = "Please drop supported files (see file picker for full list)";
      }
    }
  }
</script>

<div class="app-layout">
  <!-- Top Section: File Input + Live Preview (Side by Side) -->
  <div class="input-preview-container">
    <!-- File Drop Zone -->
    <div class="file-input-section">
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
            <p class="prompt-text">Drop files here or click to browse</p>
            <p class="prompt-subtext">Supports Markdown, HTML, LaTeX, DOCX, EPUB, and many more • Multiple files supported</p>
          </div>
        {/if}
      </div>
    </div>

    <!-- Live Preview Panel -->
    {#if selectedFiles.length > 0}
      <div class="preview-section">
        <div class="preview-panel-header">
          <div class="preview-title-section">
            <h3>Live Preview</h3>
            {#if previewHtml.length > 1}
              <span class="preview-counter">{currentPreviewIndex + 1} / {previewHtml.length}</span>
            {/if}
          </div>
          <div class="preview-actions">
            <button 
              class="refresh-preview-btn" 
              onclick={generatePreviews}
              disabled={isGeneratingPreview}
              aria-label="Refresh preview"
            >
              <svg fill="none" stroke="currentColor" viewBox="0 0 24 24" class:animate-spin={isGeneratingPreview}>
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
              </svg>
            </button>
            <button class="close-preview-btn" onclick={() => showPreview = false} aria-label="Close preview">
              <svg fill="currentColor" viewBox="0 0 20 20">
                <path fill-rule="evenodd" d="M4.293 4.293a1 1 0 011.414 0L10 8.586l4.293-4.293a1 1 0 111.414 1.414L11.414 10l4.293 4.293a1 1 0 01-1.414 1.414L10 11.414l-4.293 4.293a1 1 0 01-1.414-1.414L8.586 10 4.293 5.707a1 1 0 010-1.414z" clip-rule="evenodd" />
              </svg>
            </button>
          </div>
        </div>
        {#if isGeneratingPreview}
          <div class="preview-loading">
            <svg class="spinner" fill="none" viewBox="0 0 24 24">
              <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle>
              <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>
            </svg>
            <p>Generating preview...</p>
          </div>
        {:else if previewError}
          <div class="preview-error">
            <svg fill="currentColor" viewBox="0 0 20 20">
              <path fill-rule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zM8.707 7.293a1 1 0 00-1.414 1.414L8.586 10l-1.293 1.293a1 1 0 101.414 1.414L10 11.414l1.293 1.293a1 1 0 001.414-1.414L11.414 10l1.293-1.293a1 1 0 00-1.414-1.414L10 8.586 8.707 7.293z" clip-rule="evenodd" />
            </svg>
            <p class="error-title">Preview Error</p>
            <p class="error-message">{previewError}</p>
          </div>
        {:else if previewHtml.length > 0}
          {#if previewHtml.length > 1}
            <div class="preview-carousel-controls">
              <button 
                class="carousel-btn prev-btn"
                onclick={previousPreview}
                disabled={currentPreviewIndex === 0}
                aria-label="Previous file"
              >
                <svg fill="currentColor" viewBox="0 0 20 20">
                  <path fill-rule="evenodd" d="M12.707 5.293a1 1 0 010 1.414L9.414 10l3.293 3.293a1 1 0 01-1.414 1.414l-4-4a1 1 0 010-1.414l4-4a1 1 0 011.414 0z" clip-rule="evenodd" />
                </svg>
              </button>
              <span class="carousel-indicator">
                {selectedFiles[currentPreviewIndex]?.split(/[\\\/]/).pop() || ''}
              </span>
              <button 
                class="carousel-btn next-btn"
                onclick={nextPreview}
                disabled={currentPreviewIndex === previewHtml.length - 1}
                aria-label="Next file"
              >
                <svg fill="currentColor" viewBox="0 0 20 20">
                  <path fill-rule="evenodd" d="M7.293 14.707a1 1 0 010-1.414L10.586 10 7.293 6.707a1 1 0 011.414-1.414l4 4a1 1 0 010 1.414l-4 4a1 1 0 01-1.414 0z" clip-rule="evenodd" />
                </svg>
              </button>
            </div>
          {/if}
          <div class="preview-iframe-container">
            <iframe
              title="Live preview"
              srcdoc={previewHtml[currentPreviewIndex]}
              sandbox="allow-same-origin"
              class="preview-iframe"
            ></iframe>
          </div>
        {/if}
      </div>
    {:else}
      <div class="preview-placeholder">
        <svg fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" />
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M2.458 12C3.732 7.943 7.523 5 12 5c4.478 0 8.268 2.943 9.542 7-1.274 4.057-5.064 7-9.542 7-4.477 0-8.268-2.943-9.542-7z" />
        </svg>
        <p>Select files to see live preview</p>
      </div>
    {/if}
  </div>

  <!-- Bottom Section: Conversion Options and Queue -->
  <div class="options-container">
    {#if conversionQueue.length > 0}
      <div class="conversion-queue">
        <h3>Conversion Queue ({conversionQueue.length} file{conversionQueue.length !== 1 ? 's' : ''})</h3>
        <div class="queue-list">
      {#each conversionQueue as item, index}
        <div class="queue-item" class:success={item.status === 'success'} class:error={item.status === 'error'} class:processing={item.status === 'processing'}>
          <div class="queue-item-header">
            <div class="queue-item-info">
              <span class="queue-item-name">{item.name}</span>
              <span class="queue-item-format">→ {item.outputFormat.toUpperCase()}</span>
            </div>
            <div class="queue-item-actions">
              {#if item.status === 'pending'}
                <button class="remove-button" onclick={() => removeFromQueue(index)} aria-label="Remove from queue">
                  <svg fill="currentColor" viewBox="0 0 20 20">
                    <path fill-rule="evenodd" d="M4.293 4.293a1 1 0 011.414 0L10 8.586l4.293-4.293a1 1 0 111.414 1.414L11.414 10l4.293 4.293a1 1 0 01-1.414 1.414L10 11.414l-4.293 4.293a1 1 0 01-1.414-1.414L8.586 10 4.293 5.707a1 1 0 010-1.414z" clip-rule="evenodd" />
                  </svg>
                </button>
              {/if}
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
      <optgroup label="Documents">
        <option value="html">HTML</option>
        <option value="pdf">PDF</option>
        <option value="docx">Word (DOCX)</option>
        <option value="odt">OpenDocument (ODT)</option>
        <option value="rtf">Rich Text Format (RTF)</option>
      </optgroup>
      <optgroup label="Markup Languages">
        <option value="latex">LaTeX</option>
        <option value="markdown">Markdown</option>
        <option value="gfm">GitHub Flavored Markdown</option>
        <option value="commonmark">CommonMark</option>
        <option value="asciidoc">AsciiDoc</option>
        <option value="rst">reStructuredText</option>
        <option value="org">Org-mode</option>
        <option value="mediawiki">MediaWiki</option>
        <option value="textile">Textile</option>
        <option value="context">ConTeXt</option>
      </optgroup>
      <optgroup label="Presentations">
        <option value="pptx">PowerPoint (PPTX)</option>
        <option value="beamer">Beamer (PDF Slides)</option>
        <option value="revealjs">Reveal.js (HTML Slides)</option>
        <option value="dzslides">DZSlides (HTML Slides)</option>
      </optgroup>
      <optgroup label="eBooks">
        <option value="epub">EPUB</option>
        <option value="epub3">EPUB3</option>
      </optgroup>
      <optgroup label="Other">
        <option value="plain">Plain Text</option>
        <option value="man">Man Page</option>
      </optgroup>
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

  <div class="button-group">
    <button
      class="add-queue-button"
      onclick={addToQueue}
      disabled={selectedFiles.length === 0}
    >
      Add to Queue ({selectedFiles.length} file{selectedFiles.length !== 1 ? 's' : ''})
    </button>

    <button
      class="convert-button"
      onclick={convertDocument}
      disabled={conversionQueue.length === 0 || converting}
    >
      {converting ? "Converting..." : `Convert Queue (${conversionQueue.length} file${conversionQueue.length !== 1 ? 's' : ''})`}
    </button>
  </div>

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
  </div>
</div>

<style>
  /* Main Layout */
  .app-layout {
    display: flex;
    flex-direction: column;
    gap: 1.5rem;
    padding: 1rem;
  }

  /* Input + Preview Section (Top) */
  .input-preview-container {
    display: flex;
    gap: 1.5rem;
    min-height: 400px;
  }

  .file-input-section {
    flex: 1;
    min-width: 0;
  }

  .preview-section {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    background: white;
    border: 1px solid #e2e8f0;
    border-radius: 8px;
    overflow: hidden;
  }

  .preview-placeholder {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    background: #f7fafc;
    border: 2px dashed #cbd5e0;
    border-radius: 8px;
    padding: 2rem;
    color: #a0aec0;
  }

  .preview-placeholder svg {
    width: 64px;
    height: 64px;
    margin-bottom: 1rem;
  }

  .preview-placeholder p {
    font-size: 1rem;
    margin: 0;
  }

  /* Options Section (Bottom) */
  .options-container {
    display: flex;
    flex-direction: column;
    gap: 1.5rem;
  }

  /* Preview Panel */
  .preview-panel-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 1rem;
    border-bottom: 1px solid #e2e8f0;
    background: #f7fafc;
  }

  .preview-title-section {
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }

  .preview-title-section h3 {
    margin: 0;
    font-size: 1rem;
    font-weight: 600;
    color: #2d3748;
  }

  .preview-counter {
    font-size: 0.875rem;
    color: #718096;
    background: #e2e8f0;
    padding: 0.25rem 0.5rem;
    border-radius: 4px;
  }

  .preview-actions {
    display: flex;
    gap: 0.5rem;
  }

  .refresh-preview-btn,
  .close-preview-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 32px;
    height: 32px;
    padding: 0;
    background: white;
    border: 1px solid #e2e8f0;
    border-radius: 4px;
    cursor: pointer;
    transition: all 0.2s;
  }

  .refresh-preview-btn:hover {
    background: #4299e1;
    border-color: #4299e1;
    color: white;
  }

  .close-preview-btn:hover {
    background: #f56565;
    border-color: #f56565;
    color: white;
  }

  .refresh-preview-btn svg,
  .close-preview-btn svg {
    width: 16px;
    height: 16px;
  }

  .refresh-preview-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .refresh-preview-btn:disabled:hover {
    background: white;
    color: inherit;
  }

  /* Preview States */
  .preview-loading,
  .preview-error {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 2rem;
    gap: 1rem;
  }

  .preview-loading .spinner {
    width: 48px;
    height: 48px;
    color: #4299e1;
    animation: spin 1s linear infinite;
  }

  .preview-loading p {
    margin: 0;
    color: #718096;
  }

  .preview-error svg {
    width: 48px;
    height: 48px;
    color: #f56565;
  }

  .preview-error .error-title {
    margin: 0;
    font-weight: 600;
    color: #c53030;
  }

  .preview-error .error-message {
    margin: 0;
    color: #718096;
    text-align: center;
    max-width: 400px;
  }

  /* Carousel Controls */
  .preview-carousel-controls {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0.75rem 1rem;
    border-bottom: 1px solid #e2e8f0;
    background: #fafafa;
  }

  .carousel-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 32px;
    height: 32px;
    padding: 0;
    background: white;
    border: 1px solid #e2e8f0;
    border-radius: 4px;
    cursor: pointer;
    transition: all 0.2s;
  }

  .carousel-btn:hover:not(:disabled) {
    background: #4299e1;
    border-color: #4299e1;
    color: white;
  }

  .carousel-btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .carousel-btn svg {
    width: 16px;
    height: 16px;
  }

  .carousel-indicator {
    flex: 1;
    text-align: center;
    font-size: 0.875rem;
    font-weight: 500;
    color: #2d3748;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    padding: 0 1rem;
  }

  /* Preview iframe */
  .preview-iframe-container {
    flex: 1;
    overflow: hidden;
    background: white;
  }

  .preview-iframe {
    width: 100%;
    height: 100%;
    border: none;
  }

  /* Responsive Layout */
  @media (max-width: 1024px) {
    .input-preview-container {
      flex-direction: column;
    }

    .file-input-section,
    .preview-section {
      max-width: none;
      min-width: 0;
    }

    .preview-panel {
      min-height: 500px;
    }
  }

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

  .queue-item-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }

  .queue-item-info {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    flex: 1;
    min-width: 0;
  }

  .queue-item-name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .queue-item-format {
    font-size: 0.75rem;
    padding: 0.125rem 0.5rem;
    background: #4299e1;
    color: white;
    border-radius: 9999px;
    white-space: nowrap;
    font-weight: 600;
  }

  .queue-item-actions {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .remove-button {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 24px;
    padding: 0;
    background: transparent;
    border: none;
    color: #a0aec0;
    cursor: pointer;
    border-radius: 4px;
    transition: all 0.2s;
  }

  .remove-button:hover {
    background: #fed7d7;
    color: #c53030;
  }

  .remove-button svg {
    width: 16px;
    height: 16px;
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
