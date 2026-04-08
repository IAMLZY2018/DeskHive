import { describe, it, expect } from 'vitest';
import { convertToTree } from './tree';
import type { Todo } from '../types';

describe('convertToTree function', () => {
  it('should return empty array when input is empty', () => {
    const result = convertToTree([]);
    expect(result).toEqual([]);
  });

  it('should create root nodes for todos without parentId', () => {
    const todos: Todo[] = [
      { id: '1', text: 'Task 1', completed: false, createdAt: Date.now(), order: 0, groupId: 'default', priority: 0 },
      { id: '2', text: 'Task 2', completed: false, createdAt: Date.now(), order: 1, groupId: 'default', priority: 0 }
    ];
    
    const result = convertToTree(todos);
    expect(result.length).toBe(2);
    expect(result[0].id).toBe('1');
    expect(result[1].id).toBe('2');
    expect(result[0].children).toEqual([]);
    expect(result[1].children).toEqual([]);
  });

  it('should correctly build tree structure with parent-child relationships', () => {
    const todos: Todo[] = [
      { id: '1', text: 'Parent Task', completed: false, createdAt: Date.now(), order: 0, groupId: 'default', priority: 0 },
      { id: '2', text: 'Child Task 1', completed: false, createdAt: Date.now(), order: 1, groupId: 'default', priority: 0, parentId: '1' },
      { id: '3', text: 'Child Task 2', completed: false, createdAt: Date.now(), order: 2, groupId: 'default', priority: 0, parentId: '1' }
    ];
    
    const result = convertToTree(todos);
    expect(result.length).toBe(1);
    expect(result[0].id).toBe('1');
    expect(result[0].children.length).toBe(2);
    expect(result[0].children[0].id).toBe('2');
    expect(result[0].children[1].id).toBe('3');
  });

  it('should handle multiple levels of nesting', () => {
    const todos: Todo[] = [
      { id: '1', text: 'Root Task', completed: false, createdAt: Date.now(), order: 0, groupId: 'default', priority: 0 },
      { id: '2', text: 'Child Task 1', completed: false, createdAt: Date.now(), order: 1, groupId: 'default', priority: 0, parentId: '1' },
      { id: '3', text: 'Grandchild Task', completed: false, createdAt: Date.now(), order: 2, groupId: 'default', priority: 0, parentId: '2' }
    ];
    
    const result = convertToTree(todos);
    expect(result.length).toBe(1);
    expect(result[0].id).toBe('1');
    expect(result[0].children.length).toBe(1);
    expect(result[0].children[0].id).toBe('2');
    expect(result[0].children[0].children.length).toBe(1);
    expect(result[0].children[0].children[0].id).toBe('3');
  });

  it('should ignore children with non-existent parent IDs', () => {
    const todos: Todo[] = [
      { id: '1', text: 'Task 1', completed: false, createdAt: Date.now(), order: 0, groupId: 'default', priority: 0 },
      { id: '2', text: 'Task 2', completed: false, createdAt: Date.now(), order: 1, groupId: 'default', priority: 0, parentId: 'non-existent' }
    ];
    
    const result = convertToTree(todos);
    expect(result.length).toBe(2);
    expect(result[0].id).toBe('1');
    expect(result[1].id).toBe('2');
    expect(result[0].children).toEqual([]);
    expect(result[1].children).toEqual([]);
  });

  it('should maintain all properties of original todos', () => {
    const todos: Todo[] = [
      { 
        id: '1', 
        text: 'Task 1', 
        completed: true, 
        createdAt: Date.now(), 
        completedAt: Date.now(), 
        deadline: Date.now() + 86400000,
        order: 0, 
        groupId: 'default', 
        priority: 1,
        color: '#FF0000',
        parentId: undefined
      }
    ];
    
    const result = convertToTree(todos);
    expect(result.length).toBe(1);
    expect(result[0].id).toBe('1');
    expect(result[0].text).toBe('Task 1');
    expect(result[0].completed).toBe(true);
    expect(result[0].createdAt).toBeDefined();
    expect(result[0].completedAt).toBeDefined();
    expect(result[0].deadline).toBeDefined();
    expect(result[0].order).toBe(0);
    expect(result[0].groupId).toBe('default');
    expect(result[0].priority).toBe(1);
    expect(result[0].color).toBe('#FF0000');
    expect(result[0].parentId).toBeUndefined();
  });
});