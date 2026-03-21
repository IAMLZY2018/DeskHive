import type { Todo, TodoNode } from '../types';

export function convertToTree(todos: Todo[]): TodoNode[] {
  const todoMap = new Map<string, TodoNode>();
  
  todos.forEach(todo => {
    todoMap.set(todo.id, {
      ...todo,
      children: []
    });
  });
  
  const rootNodes: TodoNode[] = [];
  
  todos.forEach(todo => {
    const node = todoMap.get(todo.id)!;
    if (todo.parentId && todoMap.has(todo.parentId)) {
      const parentNode = todoMap.get(todo.parentId)!;
      parentNode.children.push(node);
    } else {
      rootNodes.push(node);
    }
  });
  
  return rootNodes;
}