/** DataTable 的列定义；各页面共用同一份类型。 */
export type Column = {
    key: string;
    label: string;
    align?: 'left' | 'center' | 'right';
    width?: string;
    sortable?: boolean;
    class?: string;
};
