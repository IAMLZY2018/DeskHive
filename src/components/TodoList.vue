<template>
  <div class="todo-list-wrapper">
    <draggable 
      v-model="localTodos"
      item-key="id"
      :class="['todo-list', { 'with-border': props.showBorder }]"
      group="todos"
      :animation="250"
      handle=".drag-handle"
      ghost-class="ghost"
      chosen-class="chosen"
      drag-class="drag"
      :force-fallback="true"
      @start="onDragStart"
      @end="onDragEnd"
      @change="onChange"
    >
      <template #item="{ element, index }">
        <div class="todo-item-wrapper">
          <TodoItem
            :todo="element"
            :index="index"
            :is-completed-list="props.isCompletedList"
            :priority-color="props.priorityColor"
            :children="element.children || []"
            :depth="getDepth(element.id)"
            @toggle="toggleTodo"
            @delete="deleteTodo"
            @contextmenu="showContextMenu"
            @edit="(todo) => emit('edit', todo)"
            @toggle-priority="(todo) => emit('togglePriority', todo)"
            @indent="indentTask"
            @outdent="outdentTask"
          />
        </div>
      </template>
    </draggable>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue';
import VueDraggable from 'vuedraggable';
import TodoItem from './TodoItem.vue';
import type { Todo, TodoNode } from '../types';

const draggable = VueDraggable;

interface Props {
  todos: TodoNode[];
  isCompletedList?: boolean;
  showBorder?: boolean;
  priorityColor?: string;
}

const props = defineProps<Props>();

const emit = defineEmits<{
  toggle: [index: number];
  delete: [index: number];
  contextmenu: [event: MouseEvent, todo: Todo];
  edit: [todo: Todo];
  togglePriority: [todo: Todo];
  reorder: [newOrder: TodoNode[]];
  'drag-start': [todo: Todo];
  'drag-end': [];
  'change': [event: any];
  indent: [todo: Todo];
  outdent: [todo: Todo];
}>();

// 存储节点的深度映射
const depthMap = ref<Map<string, number>>(new Map());

const localTodos = computed({
  get: () => props.todos as Todo[],
  set: (value) => {
    // 触发 reorder 事件，传递新的顺序
    emit('reorder', value as TodoNode[]);
  }
});

function toggleTodo(index: number) {
  emit('toggle', index);
}

function deleteTodo(index: number) {
  emit('delete', index);
}

function showContextMenu(event: MouseEvent, todo: Todo) {
  emit('contextmenu', event, todo);
}

function onDragStart(evt: any) {
  // 拖拽开始，通知父组件
  const draggedTodo = props.todos[evt.oldIndex];
  if (draggedTodo) {
    emit('drag-start', draggedTodo);
  }
}

function onDragEnd(_evt: any) {
  // 拖拽结束，通知父组件
  emit('drag-end');
}

function onChange(evt: any) {
  console.log('TodoList onChange:', evt);
  // 拖拽变化事件（添加、移除或移动）
  emit('change', evt);
}

// 缩进任务
function indentTask(todo: Todo) {
  // 在实际实现中，这需要知道要缩进到哪个父任务
  // 这里我们暂时不实现具体逻辑，只是发出事件
  console.log('Indent task:', todo.id);
}

// 取消缩进任务
function outdentTask(todo: Todo) {
  // 发出事件让父组件处理
  console.log('Outdent task:', todo.id);
  // 找到当前任务的索引并发出事件
  const index = props.todos.findIndex(t => t.id === todo.id);
  if (index !== -1) {
    // 这里需要更复杂的逻辑来处理树结构中的位置
    // 暂时只发出事件
  }
}
// 计算节点的深度
function getDepth(id: string): number {
  // 这里需要实现根据父子关系计算深度的逻辑
  // 简单实现：遍历所有节点，找到从根到该节点的路径长度
  const findNodeDepth = (nodeId: string, todos: Todo[], currentDepth = 0): number => {
    const node = todos.find(t => t.id === nodeId);
    if (!node || !node.parentId) return currentDepth;
    
    // 找到父节点
    const parent = todos.find(t => t.id === node.parentId);
    if (!parent) return currentDepth;
    
    // 递归计算父节点的深度
    return findNodeDepth(node.parentId, todos, currentDepth + 1);
  };
  
  return findNodeDepth(id, props.todos);
}

</script>

<style scoped>
.todo-list-wrapper {
  width: 100%;
}

.todo-list {
  min-height: 0;
  width: 100%;
  display: flex;
  flex-direction: column;
  gap: 2px;
  position: relative;
  z-index: 1;
}

.todo-list.with-border {
  background: transparent;
  border-radius: clamp(6px, 1.2vw, 8px);
  border: none;
  padding: clamp(2px, 0.5vh, 3px);
  transition: background 0.3s ease;
}

/* 拖动悬停时的高亮效果 */
.todo-list.with-border:has(.sortable-drag) {
  background: rgba(59, 130, 246, 0.05);
}

.todo-item-wrapper {
  width: 100%;
}

/* 拖动时的占位符 - 保持原样 */
.ghost {
  opacity: 1 !important;
}

/* 被选中准备拖动的项 */
.chosen {
  opacity: 1;
}

/* 正在拖动中的项 - 完全隐藏 */
.drag {
  opacity: 0 !important;
  visibility: hidden !important;
}

/* 夜间主题 */
body.dark-theme .todo-list.with-border {
  background: transparent;
}
</style>
