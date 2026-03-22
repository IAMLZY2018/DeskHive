<template>
  <div class="todo-node-wrapper">
    <!-- 任务内容行 -->
    <div
      class="todo-item-row"
      :style="{
        marginLeft: (props.depth || 0) * 24 + 'px',
        width: `calc(100% - ${(props.depth || 0) * 24}px)`
      }"
      :class="{ completed: props.todo.completed }"
      @dblclick="togglePriority"
      @contextmenu.prevent="showContextMenu"
    >
      <span
        class="todo-dot"
        :style="{ backgroundColor: getPriorityColor() }"
      ></span>
      <span v-if="props.children && props.children.length > 0"
            class="collapse-toggle"
            @click.stop="toggleCollapse">
        {{ isCollapsed ? '▶' : '▼' }}
      </span>
      <span class="indent-spacer" v-else-if="props.depth && props.depth > 0">
      </span>
      <span class="todo-text">{{ props.todo.text }}</span>

      <!-- 悬浮操作按钮区域 -->
      <div class="action-buttons">
        <Tooltip
          v-if="!props.todo.completed"
          text="完成"
          :delay="500"
        >
          <button
            class="action-btn complete-btn"
            @click.stop="toggleTodo"
          >
            <svg viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
              <path d="M20 6L9 17L4 12" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"/>
            </svg>
          </button>
        </Tooltip>
        <Tooltip
          v-else
          text="撤销"
          :delay="500"
        >
          <button
            class="action-btn uncomplete-btn"
            @click.stop="toggleTodo"
          >
            <svg viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
              <path d="M3 12C3 16.9706 7.02944 21 12 21C16.9706 21 21 16.9706 21 12C21 7.02944 16.9706 3 12 3C9.5 3 7.25 4.1 5.75 5.85" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>
              <path d="M3 3V8H8" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
            </svg>
          </button>
        </Tooltip>
        <Tooltip
          text="拖动排序"
          :delay="500"
        >
          <button
            class="action-btn drag-btn drag-handle"
            @click.stop
            @mousedown.stop
          >
            <svg viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
              <path d="M8 6H16M8 12H16M8 18H16" stroke="currentColor" stroke-width="2.5" stroke-linecap="round"/>
            </svg>
          </button>
        </Tooltip>
      </div>

      <!-- 时间指示器 - 放到最右侧 -->
      <Tooltip
        v-if="props.todo.completed"
        :text="getCompletedDaysTooltip()"
        :delay="300"
      >
        <div class="completed-indicator">
          {{ getCompletedDaysText() }}
        </div>
      </Tooltip>
    </div>

    <!-- 子任务列表 -->
    <div v-if="!isCollapsed && props.children && props.children.length > 0" class="children-list">
      <TodoItem
        v-for="(child, index) in props.children"
        :key="child.id"
        :todo="child"
        :index="index"
        :priority-color="props.priorityColor"
        :depth="(props.depth || 0) + 1"
        @toggle="$emit('toggle', $event)"
        @contextmenu="$emit('contextmenu', $event, child)"
        @edit="$emit('edit', child)"
        @toggle-priority="$emit('togglePriority', child)"
        @indent="indentTask"
        @outdent="outdentTask"
      />
    </div>
  </div>
</template>

<script setup lang="ts">
import { inject, computed, ref } from 'vue';
import type { Ref } from 'vue';
import Tooltip from './Tooltip.vue';
import type { Todo, TodoNode } from '../types';

// 声明全局变量（从App.vue传递过来）
declare const todos: { value: any[] };
declare const setTaskParentId: (id: string, parentId: string | undefined) => void;
declare const saveTodoData: () => void;

interface Props {
  todo: Todo;
  index: number;
  isCompletedList?: boolean;
  priorityColor?: string;
  children?: TodoNode[];
  depth?: number;
}

const props = defineProps<Props>();

const emit = defineEmits<{
  toggle: [index: number];
  contextmenu: [event: MouseEvent, todo: Todo];
  edit: [todo: Todo];
  togglePriority: [todo: Todo];
  indent: [todo: Todo];
  outdent: [todo: Todo];
}>();

// 折叠状态
const isCollapsed = ref(false);

function toggleCollapse() {
  isCollapsed.value = !isCollapsed.value;
}

// 缩进任务
function indentTask() {
  // 找到当前任务的父任务（如果有的话）
  const currentParentId = props.todo.parentId;
  
  // 如果已经有父任务，尝试找到父任务的父任务作为新的父任务
  if (currentParentId) {
    const parentTodo = todos.value.find(t => t.id === currentParentId);
    if (parentTodo && parentTodo.parentId) {
      setTaskParentId(props.todo.id, parentTodo.parentId);
    }
  } else {
    // 如果没有父任务，需要选择一个合适的父任务
    // 这里可以实现选择父任务的逻辑，暂时先不实现
    console.log('需要选择父任务');
  }
  saveTodoData();
}

// 取消缩进任务
function outdentTask() {
  // 获取当前任务的父任务ID
  const currentParentId = props.todo.parentId;
  if (!currentParentId) return; // 已经是最顶层
  
  // 获取父任务
  const parentTodo = todos.value.find(t => t.id === currentParentId);
  if (!parentTodo) return;
  
  // 将当前任务的父ID设置为父任务的父ID（即提升一级）
  setTaskParentId(props.todo.id, parentTodo.parentId || undefined);
  saveTodoData();
}

// 注入当前时间戳（用于倒计时实时更新）
const currentTimestamp = inject<Ref<number>>('currentTimestamp');

// 计算已创建天数（响应式）
const daysCreated = computed(() => {
  // 如果任务已完成，使用完成时间计算耗时
  if (props.todo.completed && props.todo.completedAt) {
    const completedTime = props.todo.completedAt * 1000;
    const createdTime = props.todo.createdAt * 1000;
    const diffMs = completedTime - createdTime;
    return Math.floor(diffMs / (1000 * 60 * 60 * 24));
  }

  // 未完成的任务，使用当前时间计算已创建天数
  const now = currentTimestamp?.value || Date.now();
  const createdTime = props.todo.createdAt * 1000;
  const diffMs = now - createdTime;
  return Math.floor(diffMs / (1000 * 60 * 60 * 24));
});

function calculateDaysCreated(timestamp: number): number {
  // 使用计算属性的值
  return daysCreated.value;
}

// 判断是否逾期（响应式）
const isOverdueComputed = computed(() => {
  if (!props.todo.deadline) return false;
  // 依赖 currentTimestamp 以实现自动更新
  const now = currentTimestamp?.value || Date.now();
  return props.todo.deadline < Math.floor(now / 1000);
});

function isOverdue(deadline: number): boolean {
  // 使用计算属性的值
  return isOverdueComputed.value;
}

// 倒计时文本（响应式）
const countdownText = computed(() => {
  if (!props.todo.deadline) return '';

  // 依赖 currentTimestamp 以实现自动更新
  const now = currentTimestamp?.value || Date.now();
  const nowSeconds = Math.floor(now / 1000);
  const diff = props.todo.deadline - nowSeconds;

  if (diff <= 0) {
    const overdueDiff = Math.abs(diff);
    if (overdueDiff < 60) {
      return '已超时';
    } else if (overdueDiff < 3600) {
      const minutes = Math.floor(overdueDiff / 60);
      return `${minutes}分钟`;
    } else if (overdueDiff < 86400) {
      const hours = Math.floor(overdueDiff / 3600);
      const minutes = Math.floor((overdueDiff % 3600) / 60);
      return minutes > 0 ? `${hours}时${minutes}分` : `${hours}时`;
    } else {
      const days = Math.floor(overdueDiff / 86400);
      const hours = Math.floor((overdueDiff % 86400) / 3600);
      return hours > 0 ? `${days}天${hours}时` : `${days}天`;
    }
  }

  if (diff < 60) {
    return '即将到期';
  } else if (diff < 3600) {
    const minutes = Math.floor(diff / 60);
    return `${minutes}分钟`;
  } else if (diff < 86400) {
    const hours = Math.floor(diff / 3600);
    const minutes = Math.floor((diff % 3600) / 60);
    return minutes > 0 ? `${hours}时${minutes}分` : `${hours}时`;
  } else {
    const days = Math.floor(diff / 86400);
    const hours = Math.floor((diff % 86400) / 3600);
    return hours > 0 ? `${days}天${hours}时` : `${days}天`;
  }
});

function getCountdownText(deadline: number): string {
  // 使用计算属性的值
  return countdownText.value;
}

function toggleTodo() {
  emit('toggle', props.index);
}

function editTodo() {
  emit('edit', props.todo);
}

function togglePriority() {
  emit('togglePriority', props.todo);
}

function getPriorityColor(): string {
  // 优先级 1 = 自定义颜色，0 = 灰色
  return props.todo.priority === 1 ? (props.priorityColor || '#FF9800') : '#d2dbd6';
}

function showContextMenu(event: MouseEvent) {
  emit('contextmenu', event, props.todo);
}

// function formatCreatedDate(timestamp: number): string {
//   const date = new Date(timestamp * 1000);
//   const year = date.getFullYear();
//   const month = String(date.getMonth() + 1).padStart(2, '0');
//   const day = String(date.getDate()).padStart(2, '0');
//   return `${year}-${month}-${day}`;
// }

function formatDeadlineDateTime(timestamp: number): string {
  const date = new Date(timestamp * 1000);
  const year = date.getFullYear();
  const month = String(date.getMonth() + 1).padStart(2, '0');
  const day = String(date.getDate()).padStart(2, '0');
  const hours = String(date.getHours()).padStart(2, '0');
  const minutes = String(date.getMinutes()).padStart(2, '0');
  return `${year}-${month}-${day} ${hours}:${minutes}`;
}

function getDaysIndicatorTooltip(): string {
  const days = calculateDaysCreated(props.todo.createdAt);
  return `已创建 ${days} 天`;
}

function getCompletedDaysText(): string {
  const days = calculateDaysCreated(props.todo.createdAt);
  return days < 1 ? '当天完成' : `耗时${days}天`;
}

function getCompletedDaysTooltip(): string {
  const days = calculateDaysCreated(props.todo.createdAt);
  if (days < 1) {
    return '当天创建并完成';
  }
  return `从创建到完成耗时 ${days} 天`;
}

function getCountdownTooltip(): string {
  if (!props.todo.deadline) return '';
  const deadlineDateTime = formatDeadlineDateTime(props.todo.deadline);
  const now = Math.floor(Date.now() / 1000);
  const isOverdueNow = props.todo.deadline < now;

  if (isOverdueNow) {
    return `已超时 ${deadlineDateTime}`;
  } else {
    return `截止 ${deadlineDateTime}`;
  }
}
</script>

<style scoped>
.todo-item-row {
  background: rgba(255, 255, 255, 0.9);
  padding: 5px 9px;
  margin-bottom: 0;
  border-radius: 7px;
  display: flex;
  align-items: center;
  gap: 7px;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.08);
  transition: all 0.4s cubic-bezier(0.4, 0, 0.2, 1);
  border: 1px solid rgba(229, 231, 235, 0.15);
  backdrop-filter: blur(10px);
  min-height: 30px;
  cursor: default;
  position: relative;
  width: 100%;
  z-index: 1;
}

.todo-node-wrapper {
  display: flex;
  flex-direction: column;
  width: 100%;
}

.indent-spacer {
  display: inline-block;
  width: 16px; /* 与折叠箭头宽度一致 */
  flex-shrink: 0;
}


.todo-item-row:last-child {
  margin-bottom: 0;
}

.todo-item-row:hover {
  transform: translateY(-2px);
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.15);
  border-color: rgba(229, 231, 235, 0.2);
  z-index: 100;
}

/* 悬浮操作按钮区域 */
.action-buttons {
  position: absolute;
  right: 6px;
  top: 50%;
  transform: translateY(-50%);
  display: flex;
  gap: 3px;
  opacity: 0;
  pointer-events: none;
  transition: opacity 0.2s ease;
  z-index: 1000000;
}

.todo-item-row:hover .action-buttons {
  opacity: 1;
  pointer-events: auto;
}

.action-btn {
  width: 20px;
  height: 20px;
  border: none;
  border-radius: 4px;
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  transition: all 0.2s ease;
  background: rgba(255, 255, 255, 0.95);
  color: #666;
  box-shadow: 0 2px 5px rgba(0, 0, 0, 0.08);
  backdrop-filter: blur(10px);
  padding: 0;
}

.action-btn svg {
  width: 12px;
  height: 12px;
}

.action-btn:hover {
  transform: scale(1.1);
  box-shadow: 0 3px 10px rgba(0, 0, 0, 0.15);
}

.action-btn:active {
  transform: scale(0.95);
}

.complete-btn:hover {
  background: #6EE748;
  color: white;
}

.complete-btn:active {
  animation: complete-pulse 0.4s ease;
}

.uncomplete-btn:hover {
  background: #FF9800;
  color: white;
}

@keyframes complete-pulse {
  0% {
    transform: scale(0.95);
  }
  50% {
    transform: scale(1.15);
    box-shadow: 0 0 0 6px rgba(110, 231, 72, 0.2);
  }
  100% {
    transform: scale(1);
  }
}

.drag-btn {
  cursor: grab;
}

.drag-btn:hover {
  background: #007aff;
  color: white;
}

.drag-btn:active {
  cursor: grabbing;
}

.todo-dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  flex-shrink: 0;
  transition: all 0.4s cubic-bezier(0.4, 0, 0.2, 1);
}

.todo-item-row.completed .todo-dot {
  opacity: 0.4;
  transform: scale(0.8);
}

.todo-text {
  font-size: 0.8rem;
  word-break: break-word;
  flex: 1;
  line-height: 1.2;
  font-weight: 500;
  color: #333;
  user-select: none;
}

.todo-item-row.completed {
  opacity: 0.7;
  transform: scale(0.98);
  background: rgba(245, 245, 245, 0.8);
}

.todo-item-row.completed .todo-text {
  text-decoration: line-through;
  color: #888;
}

.days-indicator {
  background: #FFE082;
  border-radius: 12px;
  padding: 3px 7px;
  font-size: 0.65rem;
  font-weight: bold;
  color: #333;
  margin-left: auto;
  margin-right: 4px;
  flex-shrink: 0;
  box-shadow: 0 2px 6px rgba(255, 224, 130, 0.4);
  border: 1px solid rgba(255, 224, 130, 0.6);
  user-select: none;
  white-space: nowrap;
  min-width: fit-content;
  transition: all 0.3s ease;
  cursor: help;
}

.todo-item:hover .days-indicator {
  opacity: 0;
  pointer-events: none;
}

.countdown-indicator {
  background: #6EE748;
  color: #000;
  border-radius: 12px;
  padding: 3px 7px;
  font-size: 0.65rem;
  font-weight: bold;
  margin-left: auto;
  margin-right: 4px;
  border: 1px solid rgba(110, 231, 72, 0.6);
  box-shadow: 0 2px 8px rgba(110, 231, 72, 0.3);
  backdrop-filter: blur(3px);
  flex-shrink: 0;
  white-space: nowrap;
  min-width: fit-content;
  transition: all 0.3s ease;
  user-select: none;
  cursor: help;
}

.todo-item:hover .countdown-indicator {
  opacity: 0;
  pointer-events: none;
}

.countdown-indicator.overdue {
  background: #F44336;
  color: white;
  border-color: rgba(244, 67, 54, 0.6);
  box-shadow: 0 2px 8px rgba(244, 67, 54, 0.3);
}

.countdown-indicator.overdue:hover {
  box-shadow: 0 3px 12px rgba(244, 67, 54, 0.5);
}

.countdown-indicator.completed {
  background: #9E9E9E;
  border-color: rgba(158, 158, 158, 0.6);
  box-shadow: 0 2px 8px rgba(158, 158, 158, 0.3);
  opacity: 0.8;
}

.countdown-indicator.completed.overdue {
  background: #9E9E9E;
  border-color: rgba(158, 158, 158, 0.6);
  box-shadow: 0 2px 8px rgba(158, 158, 158, 0.3);
  opacity: 0.8;
}

.completed-indicator {
  background: #9E9E9E;
  color: white;
  border-radius: 12px;
  padding: 3px 7px;
  font-size: 0.65rem;
  font-weight: bold;
  margin-left: auto;
  margin-right: 4px;
  border: 1px solid rgba(158, 158, 158, 0.6);
  box-shadow: 0 2px 8px rgba(158, 158, 158, 0.3);
  backdrop-filter: blur(3px);
  flex-shrink: 0;
  white-space: nowrap;
  min-width: fit-content;
  transition: all 0.3s ease;
  user-select: none;
  cursor: help;
  opacity: 0.8;
}

.todo-item:hover .completed-indicator {
  opacity: 0;
  pointer-events: none;
}

/* 夜间主题 */
body.dark-theme .todo-item {
  background: rgba(20, 20, 20, 0.7);
  border: none;
  color: #e0e0e0;
  box-shadow: none;
}

body.dark-theme .todo-item:hover {
  background: rgba(30, 30, 30, 0.8);
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.4);
}

body.dark-theme .todo-item-row.completed {
  background: rgba(15, 15, 15, 0.5);
}

body.dark-theme .todo-text {
  color: #e0e0e0;
}

body.dark-theme .todo-item-row.completed .todo-text {
  color: #808080;
}

body.dark-theme .action-btn {
  background: rgba(35, 35, 35, 0.95);
  color: #a0a0a0;
  box-shadow: 0 1px 4px rgba(0, 0, 0, 0.3);
}

body.dark-theme .action-btn:hover {
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.5);
}

body.dark-theme .complete-btn:hover {
  background: #6EE748;
  color: #000;
}

body.dark-theme .uncomplete-btn:hover {
  background: #FF9800;
  color: #fff;
}

body.dark-theme .drag-btn:hover {
  background: #007aff;
  color: #fff;
}

body.dark-theme .completed-indicator {
  background: #404040;
  border-color: rgba(64, 64, 64, 0.4);
  box-shadow: none;
}

/* 子任务列表 */
.children-list {
  margin-left: 0;
  border-left: 1px solid rgba(229, 231, 235, 0.2);
  padding-left: 0;
  margin-top: 2px;
  margin-bottom: 2px;
}

body.dark-theme .children-list {
  border-left-color: rgba(255, 255, 255, 0.05);
}
</style>
