<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { ElMessage } from "element-plus";
import { open } from "@tauri-apps/plugin-dialog";
import { FolderOpen, Plus, Trash2 } from "lucide-vue-next";
import { api, errorMessage } from "../api";
import { useAppStore } from "../stores/app";
import {
  COMMAND_TYPE_LABELS,
  formatValidationMessage,
} from "../lib/display";
import { COMMAND_TYPES } from "../types";
import {
  createCommandDraft,
  createEnvDraft,
  fromDraft,
  toDraft,
  type WorkspaceDraft,
} from "../lib/workspaceDraft";
import type { WorkspaceDefinition } from "../types";

const props = defineProps<{
  modelValue: boolean;
  workspace: WorkspaceDefinition | null;
  isNew: boolean;
}>();

const emit = defineEmits<{
  "update:modelValue": [value: boolean];
  saved: [];
}>();

const app = useAppStore();
const draft = ref<WorkspaceDraft | null>(null);
const validationText = ref("");
const saving = ref(false);

const dialogVisible = computed({
  get: () => props.modelValue,
  set: (value: boolean) => emit("update:modelValue", value),
});

const title = computed(() => (props.isNew ? "添加工作区" : "编辑工作区"));
const validationIsError = computed(() => validationText.value.startsWith("校验未通过"));

watch(
  () => props.modelValue,
  (visible) => {
    if (visible && props.workspace) {
      draft.value = toDraft(props.workspace, props.isNew ? null : props.workspace.id);
      validationText.value = "";
    }
  },
);

function close() {
  dialogVisible.value = false;
}

async function browseDirectory() {
  if (!draft.value) return;

  try {
    const selected = await open({
      directory: true,
      multiple: false,
      title: "选择工作目录",
      defaultPath: draft.value.workingDirectory || undefined,
    });

    if (typeof selected === "string") {
      draft.value.workingDirectory = selected;
    }
  } catch (error) {
    ElMessage.error(errorMessage(error));
  }
}

function addCommand() {
  draft.value?.commands.push(createCommandDraft());
}

function addEnvironmentVariable() {
  draft.value?.environmentVariables.push(createEnvDraft());
}

async function validateOnly() {
  if (!draft.value) return;

  try {
    const report = await api.validateWorkspace(fromDraft(draft.value));
    validationText.value = formatValidationMessage(report);
  } catch (error) {
    validationText.value = errorMessage(error);
  }
}

async function save() {
  if (!draft.value || saving.value) return;

  saving.value = true;

  try {
    const definition = fromDraft(draft.value);
    const report = await api.validateWorkspace(definition);
    validationText.value = formatValidationMessage(report);

    if (!report.isValid) {
      ElMessage.warning("校验未通过，无法保存。");
      return;
    }

    await app.saveWorkspace(draft.value.originalId, definition);
    ElMessage.success("配置已保存。");
    emit("saved");
    close();
  } catch (error) {
    const message = errorMessage(error);
    validationText.value = message;
    ElMessage.error(message);
  } finally {
    saving.value = false;
  }
}

function handleKeydown(event: KeyboardEvent) {
  if (!props.modelValue) return;
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "s") {
    event.preventDefault();
    void save();
  }
}

onMounted(() => window.addEventListener("keydown", handleKeydown));
onUnmounted(() => window.removeEventListener("keydown", handleKeydown));
</script>

<template>
  <el-dialog
    v-model="dialogVisible"
    :title="title"
    width="880px"
    top="5vh"
    class="tl-dialog"
    append-to-body
    :close-on-click-modal="false"
  >
    <div v-if="draft" class="space-y-4">
      <el-form
        label-position="top"
        class="tl-form grid grid-cols-2 gap-x-5 gap-y-1"
        @submit.prevent
      >
        <el-form-item label="Id">
          <el-input v-model="draft.id" placeholder="唯一标识，例如 workbuddy" />
        </el-form-item>
        <el-form-item label="名称">
          <el-input v-model="draft.name" placeholder="显示名称" />
        </el-form-item>

        <el-form-item label="描述" class="col-span-2">
          <el-input v-model="draft.description" placeholder="可选" />
        </el-form-item>

        <el-form-item label="工作目录" class="col-span-2">
          <div class="flex w-full gap-2">
            <el-input
              v-model="draft.workingDirectory"
              placeholder="必须是绝对路径"
            />
            <el-button :icon="FolderOpen" @click="browseDirectory">浏览…</el-button>
          </div>
        </el-form-item>

        <el-form-item label="Tab 标题">
          <el-input
            v-model="draft.terminalTitle"
            placeholder="为空时使用名称"
          />
        </el-form-item>
        <el-form-item label="Shell">
          <el-select v-model="draft.shell" class="w-full">
            <el-option label="pwsh（PowerShell 7）" value="pwsh" />
            <el-option label="powershell（Windows PowerShell）" value="powershell" />
            <el-option label="cmd（命令提示符）" value="cmd" />
          </el-select>
        </el-form-item>

        <el-form-item label="Shell 附加参数">
          <el-input
            v-model="draft.shellArguments"
            placeholder="例如 -NoProfile（在初始化参数之前传递）"
          />
        </el-form-item>
        <el-form-item label="顺序（越小越靠前）">
          <el-input-number
            v-model="draft.order"
            :step="1"
            controls-position="right"
            class="w-full"
          />
        </el-form-item>

        <el-form-item label="标签（逗号分隔）">
          <el-input v-model="draft.tags" placeholder="例如 service, dev" />
        </el-form-item>
        <el-form-item label="启用">
          <div class="flex items-center gap-2">
            <el-switch v-model="draft.enabled" />
            <span class="text-[12.5px]">启用该工作区</span>
          </div>
        </el-form-item>
      </el-form>

      <el-tabs class="min-h-[240px]">
        <el-tab-pane label="初始化命令">
          <div class="max-h-[300px] space-y-3 overflow-auto pr-1">
            <div
              v-for="(command, index) in draft.commands"
              :key="command.uid"
              class="rounded-xl border border-line bg-elevated p-3"
            >
              <div class="mb-2 flex items-center justify-between">
                <span class="tl-label">命令 {{ index + 1 }}</span>
                <el-button
                  link
                  type="danger"
                  :icon="Trash2"
                  @click="draft.commands.splice(index, 1)"
                >
                  移除
                </el-button>
              </div>
              <div class="grid grid-cols-[96px_minmax(0,1fr)] items-center gap-x-3 gap-y-2">
                <span class="tl-label">类型</span>
                <el-select v-model="command.type" size="small">
                  <el-option
                    v-for="type in COMMAND_TYPES"
                    :key="type"
                    :label="COMMAND_TYPE_LABELS[type]"
                    :value="type"
                  />
                </el-select>

                <span class="tl-label">文件路径</span>
                <el-input
                  v-model="command.fileName"
                  size="small"
                  placeholder="Executable / Script：相对工作目录或绝对路径"
                />

                <span class="tl-label">附加参数</span>
                <el-input
                  v-model="command.arguments"
                  size="small"
                  placeholder="Executable / Script 的附加参数"
                />

                <span class="tl-label">命令内容</span>
                <el-input
                  v-model="command.command"
                  size="small"
                  placeholder="ShellCommand / PowerShellFunction 的命令文本"
                />
              </div>
            </div>

            <div
              v-if="draft.commands.length === 0"
              class="rounded-xl border border-dashed border-line px-4 py-6 text-center text-[12px] text-muted"
            >
              未配置初始化命令，Tab 仅打开工作目录。
            </div>

            <el-button :icon="Plus" @click="addCommand">添加命令</el-button>
          </div>
        </el-tab-pane>

        <el-tab-pane label="环境变量">
          <div class="max-h-[300px] space-y-2 overflow-auto pr-1">
            <div
              v-for="(row, index) in draft.environmentVariables"
              :key="row.uid"
              class="grid grid-cols-[minmax(0,220px)_minmax(0,1fr)_32px] items-center gap-2"
            >
              <el-input v-model="row.key" size="small" placeholder="变量名" />
              <el-input v-model="row.value" size="small" placeholder="值" />
              <el-button
                link
                type="danger"
                :icon="Trash2"
                @click="draft.environmentVariables.splice(index, 1)"
              />
            </div>

            <div
              v-if="draft.environmentVariables.length === 0"
              class="rounded-xl border border-dashed border-line px-4 py-6 text-center text-[12px] text-muted"
            >
              暂无环境变量。
            </div>

            <el-button :icon="Plus" @click="addEnvironmentVariable">
              添加变量
            </el-button>
            <p class="tl-hint pt-1">
              说明：与 WPF 版一致，环境变量条目会被保存，但当前启动脚本不会注入到终端进程。
            </p>
          </div>
        </el-tab-pane>
      </el-tabs>

      <el-alert
        v-if="validationText"
        :type="validationIsError ? 'error' : 'success'"
        :closable="false"
        show-icon
        :title="validationText"
        class="selectable"
      />
    </div>

    <template #footer>
      <div class="flex justify-end gap-2">
        <el-button @click="validateOnly">校验</el-button>
        <el-button type="primary" :loading="saving" @click="save">保存</el-button>
        <el-button @click="close">取消</el-button>
      </div>
    </template>
  </el-dialog>
</template>
