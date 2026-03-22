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

// 新增：将修改后的树形结构重新拍平，并修正 parentId 和 order
export function flattenTreeAndUpdate(tree: TodoNode[], parentId: string | undefined = undefined): Todo[] {
  let flatList: Todo[] = [];

  tree.forEach((node, index) => {
    // 1. 抽离当前节点，更新它的 parentId 和 order
    const flatNode: Todo = {
      id: node.id,
      text: node.text,
      completed: node.completed,
      createdAt: node.createdAt,
      completedAt: node.completedAt,
      deadline: node.deadline,
      groupId: node.groupId,
      priority: node.priority,
      color: node.color,
      parentId: parentId, // 更新为当前的父级 ID
      order: index        // 按照在树数组中的索引重新排队
    };
    flatList.push(flatNode);

    // 2. 递归处理它的子节点，并将当前节点的 id 作为子节点的 parentId
    if (node.children && node.children.length > 0) {
      const childrenFlat = flattenTreeAndUpdate(node.children, node.id);
      flatList = flatList.concat(childrenFlat);
    }
  });

  return flatList;
}