import { describe, it, expect } from 'vitest';
import type { Todo, TodoNode } from './types';

describe('Todo interface', () => {
  it('should have all required properties', () => {
    const todo: Todo = {
      id: '1',
      text: 'Test task',
      completed: false,
      createdAt: Date.now(),
      order: 0,
      groupId: 'default',
      priority: 0
    };
    
    expect(todo.id).toBeDefined();
    expect(todo.text).toBeDefined();
    expect(todo.completed).toBeDefined();
    expect(todo.createdAt).toBeDefined();
    expect(todo.order).toBeDefined();
    expect(todo.groupId).toBeDefined();
    expect(todo.priority).toBeDefined();
    
    expect(todo.completedAt).toBeUndefined();
    expect(todo.deadline).toBeUndefined();
    expect(todo.color).toBeUndefined();
    expect(todo.parentId).toBeUndefined();
  });

  it('should handle optional properties correctly', () => {
    const todo: Todo = {
      id: '1',
      text: 'Test task',
      completed: false,
      createdAt: Date.now(),
      order: 0,
      groupId: 'default',
      priority: 0,
      completedAt: Date.now(),
      deadline: Date.now() + 86400000,
      color: '#FF0000',
      parentId: 'parent-id'
    };
    
    expect(todo.completedAt).toBeDefined();
    expect(todo.deadline).toBeDefined();
    expect(todo.color).toBeDefined();
    expect(todo.parentId).toBeDefined();
  });
});

describe('TodoNode interface', () => {
  it('should extend Todo and include children array', () => {
    const todoNode: TodoNode = {
      id: '1',
      text: 'Test task',
      completed: false,
      createdAt: Date.now(),
      order: 0,
      groupId: 'default',
      priority: 0,
      children: []
    };
    
    expect(todoNode.id).toBeDefined();
    expect(todoNode.text).toBeDefined();
    expect(todoNode.completed).toBeDefined();
    expect(todoNode.createdAt).toBeDefined();
    expect(todoNode.order).toBeDefined();
    expect(todoNode.groupId).toBeDefined();
    expect(todoNode.priority).toBeDefined();
    
    expect(Array.isArray(todoNode.children)).toBe(true);
    expect(todoNode.children.length).toBe(0);
  });

  it('should handle nested children correctly', () => {
    const childNode: TodoNode = {
      id: '2',
      text: 'Child task',
      completed: false,
      createdAt: Date.now(),
      order: 0,
      groupId: 'default',
      priority: 0,
      children: []
    };
    
    const parentNode: TodoNode = {
      id: '1',
      text: 'Parent task',
      completed: false,
      createdAt: Date.now(),
      order: 0,
      groupId: 'default',
      priority: 0,
      children: [childNode]
    };
    
    expect(parentNode.children.length).toBe(1);
    expect(parentNode.children[0]).toEqual(childNode);
  });
});