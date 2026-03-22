export interface Todo {
  id: string;
  text: string;
  completed: boolean;
  createdAt: number;
  completedAt?: number;
  deadline?: number;
  order: number;
  groupId: string;
  priority: number;
  color?: string;
  parentId?: string;
}

export interface TodoNode extends Todo {
  children: TodoNode[]; // 子任务数组
}

export interface TodoGroup {
  id: string;
  name: string;
  order: number; // 分组排序
  collapsed: boolean; // 是否折叠
}

export interface DateInfo {
  solar_date: string;    // 公历日期
  lunar_date: string;    // 农历日期
  weekday: string;       // 星期
  lunar_year: string;    // 农历年份
  lunar_month: string;   // 农历月份
  lunar_day: string;     // 农历日期
}