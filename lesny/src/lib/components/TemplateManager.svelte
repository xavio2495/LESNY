<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { open } from "@tauri-apps/plugin-dialog";

  interface Template {
    name: string;
    template_type: "css" | "latex" | "typst";
    path: string;
  }

  type TemplateType = "css" | "latex" | "typst";

  let selectedType = $state<TemplateType>("css");
  let templates = $state<Template[]>([]);
  let loading = $state(false);
  let error = $state<string | null>(null);
  let success = $state<string | null>(null);
  let showUpload = $state(false);
  let uploadName = $state("");
  let uploadContent = $state("");
  let selectedTemplate = $state<Template | null>(null);
  let viewingContent = $state(false);

  const templateLabels = {
    css: "CSS (HTML styling)",
    latex: "LaTeX (PDF templates)",
    typst: "Typst (Modern PDF)",
  };

  async function loadTemplates() {
    loading = true;
    error = null;

    try {
      const result = await invoke<Template[]>("list_templates", {
        templateType: selectedType,
      });
      templates = result;
    } catch (err) {
      error = `Failed to load templates: ${err}`;
    } finally {
      loading = false;
    }
  }

  async function uploadFromFile() {
    try {
      const filePath = await open({
        multiple: false,
        filters: [
          {
            name: "Template Files",
            extensions: [selectedType === "css" ? "css" : selectedType === "latex" ? "tex" : "typ"],
          },
        ],
      });

      if (!filePath) return;

      // Read file content
      const response = await fetch(`file://${filePath}`);
      const content = await response.text();

      const fileName = (filePath as string).split(/[\\/]/).pop() || "template";
      uploadName = fileName;
      uploadContent = content;
      showUpload = true;
    } catch (err) {
      error = `Failed to read file: ${err}`;
    }
  }

  async function saveTemplate() {
    if (!uploadName.trim()) {
      error = "Please enter a template name";
      return;
    }

    if (!uploadContent.trim()) {
      error = "Template content is empty";
      return;
    }

    loading = true;
    error = null;
    success = null;

    try {
      await invoke("save_template", {
        name: uploadName,
        templateType: selectedType,
        content: uploadContent,
      });

      success = `Template "${uploadName}" saved successfully`;
      showUpload = false;
      uploadName = "";
      uploadContent = "";
      await loadTemplates();
    } catch (err) {
      error = `Failed to save template: ${err}`;
    } finally {
      loading = false;
    }
  }

  async function deleteTemplate(template: Template) {
    if (!confirm(`Delete template "${template.name}"?`)) return;

    loading = true;
    error = null;
    success = null;

    try {
      await invoke("delete_template", {
        name: template.name,
        templateType: template.template_type,
      });

      success = `Template "${template.name}" deleted`;
      await loadTemplates();
    } catch (err) {
      error = `Failed to delete template: ${err}`;
    } finally {
      loading = false;
    }
  }

  async function viewTemplate(template: Template) {
    loading = true;
    error = null;

    try {
      const content = await invoke<string>("read_template", {
        name: template.name,
        templateType: template.template_type,
      });

      selectedTemplate = template;
      uploadContent = content;
      viewingContent = true;
    } catch (err) {
      error = `Failed to read template: ${err}`;
    } finally {
      loading = false;
    }
  }

  $effect(() => {
    loadTemplates();
  });
</script>

<div class="template-manager">
  <div class="header">
    <h2>Template Manager</h2>
    <button class="btn-primary" onclick={uploadFromFile}>
      <svg fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 4v16m8-8H4" />
      </svg>
      Upload Template
    </button>
  </div>

  <div class="type-selector">
    {#each Object.entries(templateLabels) as [type, label]}
      <button
        class="type-btn"
        class:active={selectedType === type}
        onclick={() => {
          selectedType = type as TemplateType;
          loadTemplates();
        }}
      >
        {label}
      </button>
    {/each}
  </div>

  {#if error}
    <div class="alert alert-error">
      <svg class="alert-icon" fill="currentColor" viewBox="0 0 20 20">
        <path fill-rule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zM8.707 7.293a1 1 0 00-1.414 1.414L8.586 10l-1.293 1.293a1 1 0 101.414 1.414L10 11.414l1.293 1.293a1 1 0 001.414-1.414L11.414 10l1.293-1.293a1 1 0 00-1.414-1.414L10 8.586 8.707 7.293z" clip-rule="evenodd" />
      </svg>
      <span>{error}</span>
      <button onclick={() => error = null}>×</button>
    </div>
  {/if}

  {#if success}
    <div class="alert alert-success">
      <svg class="alert-icon" fill="currentColor" viewBox="0 0 20 20">
        <path fill-rule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zm3.707-9.293a1 1 0 00-1.414-1.414L9 10.586 7.707 9.293a1 1 0 00-1.414 1.414l2 2a1 1 0 001.414 0l4-4z" clip-rule="evenodd" />
      </svg>
      <span>{success}</span>
      <button onclick={() => success = null}>×</button>
    </div>
  {/if}

  {#if loading}
    <div class="loading">Loading templates...</div>
  {:else if templates.length === 0}
    <div class="empty-state">
      <svg fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M7 21h10a2 2 0 002-2V9.414a1 1 0 00-.293-.707l-5.414-5.414A1 1 0 0012.586 3H7a2 2 0 00-2 2v14a2 2 0 002 2z" />
      </svg>
      <p>No {templateLabels[selectedType]} templates yet</p>
      <button class="btn-secondary" onclick={uploadFromFile}>Upload Your First Template</button>
    </div>
  {:else}
    <div class="template-list">
      {#each templates as template}
        <div class="template-item">
          <div class="template-info">
            <svg class="template-icon" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M7 21h10a2 2 0 002-2V9.414a1 1 0 00-.293-.707l-5.414-5.414A1 1 0 0012.586 3H7a2 2 0 00-2 2v14a2 2 0 002 2z" />
            </svg>
            <span class="template-name">{template.name}</span>
          </div>
          <div class="template-actions">
            <button class="btn-icon" onclick={() => viewTemplate(template)} title="View">
              <svg fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" />
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M2.458 12C3.732 7.943 7.523 5 12 5c4.478 0 8.268 2.943 9.542 7-1.274 4.057-5.064 7-9.542 7-4.477 0-8.268-2.943-9.542-7z" />
              </svg>
            </button>
            <button class="btn-icon btn-danger" onclick={() => deleteTemplate(template)} title="Delete">
              <svg fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" />
              </svg>
            </button>
          </div>
        </div>
      {/each}
    </div>
  {/if}

  {#if showUpload || viewingContent}
    <div class="modal-overlay" onclick={(e) => e.target === e.currentTarget && ((showUpload = false), (viewingContent = false))} onkeydown={(e) => e.key === 'Escape' && ((showUpload = false), (viewingContent = false))} role="button" tabindex="-1"> 
      <div class="modal">
        <div class="modal-header">
          <h3>{viewingContent ? `View: ${selectedTemplate?.name}` : "Upload Template"}</h3>
          <button onclick={() => {
            showUpload = false;
            viewingContent = false;
            uploadName = "";
            uploadContent = "";
          }} aria-label="Close modal">
            <svg fill="currentColor" viewBox="0 0 20 20">
              <path fill-rule="evenodd" d="M4.293 4.293a1 1 0 011.414 0L10 8.586l4.293-4.293a1 1 0 111.414 1.414L11.414 10l4.293 4.293a1 1 0 01-1.414 1.414L10 11.414l-4.293 4.293a1 1 0 01-1.414-1.414L8.586 10 4.293 5.707a1 1 0 010-1.414z" clip-rule="evenodd" />
            </svg>
          </button>
        </div>
        <div class="modal-body">
          {#if !viewingContent}
            <div class="form-group">
              <label for="template-name">Template Name</label>
              <input id="template-name" type="text" bind:value={uploadName} placeholder="my-template.css" />
            </div>
          {/if}
          <div class="form-group">
            <label for="template-content">Content</label>
            <textarea
              id="template-content"
              bind:value={uploadContent}
              placeholder="Paste your template content here..."
              readonly={viewingContent}
            ></textarea>
          </div>
        </div>
        {#if !viewingContent}
          <div class="modal-footer">
            <button class="btn-secondary" onclick={() => {
              showUpload = false;
              uploadName = "";
              uploadContent = "";
            }}>
              Cancel
            </button>
            <button class="btn-primary" onclick={saveTemplate}>Save Template</button>
          </div>
        {/if}
      </div>
    </div>
  {/if}
</div>

<style>
  .template-manager {
    padding: 1.5rem;
    background: white;
    border-radius: 8px;
    box-shadow: 0 1px 3px rgba(0, 0, 0, 0.1);
  }

  .header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 1.5rem;
  }

  .header h2 {
    margin: 0;
    font-size: 1.5rem;
    color: #2d3748;
  }

  .btn-primary {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.625rem 1rem;
    background: #4299e1;
    color: white;
    border: none;
    border-radius: 6px;
    font-weight: 500;
    cursor: pointer;
    transition: background 0.2s;
  }

  .btn-primary:hover {
    background: #3182ce;
  }

  .btn-primary svg {
    width: 20px;
    height: 20px;
  }

  .btn-secondary {
    padding: 0.625rem 1rem;
    background: #e2e8f0;
    color: #2d3748;
    border: none;
    border-radius: 6px;
    font-weight: 500;
    cursor: pointer;
    transition: background 0.2s;
  }

  .btn-secondary:hover {
    background: #cbd5e0;
  }

  .type-selector {
    display: flex;
    gap: 0.5rem;
    margin-bottom: 1.5rem;
    border-bottom: 2px solid #e2e8f0;
  }

  .type-btn {
    padding: 0.75rem 1.5rem;
    background: none;
    border: none;
    border-bottom: 2px solid transparent;
    color: #718096;
    font-weight: 500;
    cursor: pointer;
    transition: all 0.2s;
    margin-bottom: -2px;
  }

  .type-btn:hover {
    color: #4299e1;
  }

  .type-btn.active {
    color: #4299e1;
    border-bottom-color: #4299e1;
  }

  .alert {
    margin-bottom: 1rem;
    padding: 0.75rem 1rem;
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

  .alert button {
    margin-left: auto;
    background: none;
    border: none;
    font-size: 1.5rem;
    color: inherit;
    cursor: pointer;
    padding: 0;
    width: 24px;
    height: 24px;
  }

  .loading {
    text-align: center;
    padding: 2rem;
    color: #718096;
  }

  .empty-state {
    text-align: center;
    padding: 3rem 2rem;
  }

  .empty-state svg {
    width: 64px;
    height: 64px;
    color: #cbd5e0;
    margin-bottom: 1rem;
  }

  .empty-state p {
    color: #718096;
    margin-bottom: 1.5rem;
  }

  .template-list {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
  }

  .template-item {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 1rem;
    background: #f7fafc;
    border-radius: 6px;
    transition: background 0.2s;
  }

  .template-item:hover {
    background: #edf2f7;
  }

  .template-info {
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }

  .template-icon {
    width: 24px;
    height: 24px;
    color: #4299e1;
  }

  .template-name {
    font-weight: 500;
    color: #2d3748;
  }

  .template-actions {
    display: flex;
    gap: 0.5rem;
  }

  .btn-icon {
    padding: 0.5rem;
    background: white;
    border: 1px solid #e2e8f0;
    border-radius: 4px;
    cursor: pointer;
    transition: all 0.2s;
  }

  .btn-icon:hover {
    background: #f7fafc;
    border-color: #cbd5e0;
  }

  .btn-icon svg {
    width: 18px;
    height: 18px;
    color: #4a5568;
  }

  .btn-icon.btn-danger:hover {
    background: #fff5f5;
    border-color: #feb2b2;
  }

  .btn-icon.btn-danger:hover svg {
    color: #c53030;
  }

  .modal-overlay {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    bottom: 0;
    background: rgba(0, 0, 0, 0.5);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 1000;
  }

  .modal {
    background: white;
    border-radius: 8px;
    width: 90%;
    max-width: 600px;
    max-height: 80vh;
    display: flex;
    flex-direction: column;
  }

  .modal-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 1.5rem;
    border-bottom: 1px solid #e2e8f0;
  }

  .modal-header h3 {
    margin: 0;
    font-size: 1.25rem;
    color: #2d3748;
  }

  .modal-header button {
    background: none;
    border: none;
    padding: 0.25rem;
    cursor: pointer;
    color: #718096;
  }

  .modal-header button:hover {
    color: #2d3748;
  }

  .modal-header button svg {
    width: 24px;
    height: 24px;
  }

  .modal-body {
    padding: 1.5rem;
    overflow-y: auto;
  }

  .form-group {
    margin-bottom: 1.5rem;
  }

  .form-group:last-child {
    margin-bottom: 0;
  }

  .form-group label {
    display: block;
    margin-bottom: 0.5rem;
    font-weight: 500;
    color: #2d3748;
  }

  .form-group input,
  .form-group textarea {
    width: 100%;
    padding: 0.625rem;
    border: 1px solid #cbd5e0;
    border-radius: 4px;
    font-family: inherit;
    font-size: 0.875rem;
  }

  .form-group textarea {
    min-height: 300px;
    font-family: 'Courier New', monospace;
    resize: vertical;
  }

  .modal-footer {
    display: flex;
    justify-content: flex-end;
    gap: 0.75rem;
    padding: 1.5rem;
    border-top: 1px solid #e2e8f0;
  }
</style>
