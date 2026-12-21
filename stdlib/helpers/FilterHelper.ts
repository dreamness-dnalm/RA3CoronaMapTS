// The Filter constructor is emitted by the object script later in the manifest.
declare function ra3ts_new_Filter(handle: SystemFilter): Filter;

export class FilterBuilder {
    rule: FilterRuleEnum | nil;
    include_things: ThingEnum[] | nil;
    exclude_things: ThingEnum[] | nil;
    include_statuses: StatusEnum[] | nil;
    exclude_statuses: StatusEnum[] | nil;
    include_kind_ofs: KindOfEnum[] | nil;
    exclude_kind_ofs: KindOfEnum[] | nil;
    relationships: FilterRelationshipEnum[] | nil;

    constructor() {
        this.rule = nil;
        this.include_things = nil;
        this.exclude_things = nil;
        this.include_statuses = nil;
        this.exclude_statuses = nil;
        this.include_kind_ofs = nil;
        this.exclude_kind_ofs = nil;
        this.relationships = nil;
    }

    build(): Filter {
        const handle = FilterModule.create_filter(
            this.rule, this.relationships,
            this.include_kind_ofs, this.exclude_kind_ofs,
            this.include_statuses, this.exclude_statuses,
            this.include_things, this.exclude_things
        );
        return ra3ts_new_Filter(handle);
    }

    add_include_things(things: ThingEnum[] | ThingEnum): FilterBuilder {
        const list = this.include_things ?? [];
        this.include_things = list;
        if (type(things) === "string") {
            list.push(things);
        } else if (type(things) === "table") {
            for (const item of things) { list.push(item); }
        } else {
            LoggerModule.error("FilterBuilder:add_include_things", "things type error: " + type(things));
        }
        return this;
    }

    add_exclude_things(things: ThingEnum[] | ThingEnum): FilterBuilder {
        const list = this.exclude_things ?? [];
        this.exclude_things = list;
        if (type(things) === "string") {
            list.push(things);
        } else if (type(things) === "table") {
            for (const item of things) { list.push(item); }
        } else {
            LoggerModule.error("FilterBuilder:add_exclude_things", "things type error: " + type(things));
        }
        return this;
    }

    add_include_statuses(statuses: StatusEnum[] | StatusEnum): FilterBuilder {
        const list = this.include_statuses ?? [];
        this.include_statuses = list;
        if (type(statuses) === "string") {
            list.push(statuses);
        } else if (type(statuses) === "table") {
            for (const item of statuses) { list.push(item); }
        } else {
            LoggerModule.error("FilterBuilder:add_include_statuses", "statuses type error: " + type(statuses));
        }
        return this;
    }

    add_exclude_statuses(statuses: StatusEnum[] | StatusEnum): FilterBuilder {
        const list = this.exclude_statuses ?? [];
        this.exclude_statuses = list;
        if (type(statuses) === "string") {
            list.push(statuses);
        } else if (type(statuses) === "table") {
            for (const item of statuses) { list.push(item); }
        } else {
            LoggerModule.error("FilterBuilder:add_exclude_statuses", "statuses type error: " + type(statuses));
        }
        return this;
    }

    add_include_kind_ofs(kind_ofs: KindOfEnum[] | KindOfEnum): FilterBuilder {
        const list = this.include_kind_ofs ?? [];
        this.include_kind_ofs = list;
        if (type(kind_ofs) === "string") {
            list.push(kind_ofs);
        } else if (type(kind_ofs) === "table") {
            for (const item of kind_ofs) { list.push(item); }
        } else {
            LoggerModule.error("FilterBuilder:add_include_kind_ofs", "kind_ofs type error: " + type(kind_ofs));
        }
        return this;
    }

    add_exclude_kind_ofs(kind_ofs: KindOfEnum[] | KindOfEnum): FilterBuilder {
        const list = this.exclude_kind_ofs ?? [];
        this.exclude_kind_ofs = list;
        if (type(kind_ofs) === "string") {
            list.push(kind_ofs);
        } else if (type(kind_ofs) === "table") {
            for (const item of kind_ofs) { list.push(item); }
        } else {
            LoggerModule.error("FilterBuilder:add_exclude_kind_ofs", "kind_ofs type error: " + type(kind_ofs));
        }
        return this;
    }

    add_relationships(relationships: FilterRelationshipEnum[] | FilterRelationshipEnum): FilterBuilder {
        const list = this.relationships ?? [];
        this.relationships = list;
        if (type(relationships) === "string") {
            list.push(relationships);
        } else if (type(relationships) === "table") {
            for (const item of relationships) { list.push(item); }
        } else {
            LoggerModule.error("FilterBuilder:add_relationships", "relationships type error: " + type(relationships));
        }
        return this;
    }

    set_rule(rule: FilterRuleEnum | nil): FilterBuilder {
        if (rule === nil || type(rule) === "string") {
            this.rule = rule;
        } else {
            LoggerModule.error("FilterBuilder:add_rule", "rule type error: " + type(rule));
        }
        return this;
    }
}

export namespace FilterHelper {
    /**
     * 创建独立的过滤器构造器。添加筛选条件后调用 build()。
     */
    export function new_filter_builder(): FilterBuilder {
        return new FilterBuilder();
    }
    export function new_area_config(x: number, y: number, z: number, radius: number, dist: AreaDistTypeEnum): AreaConfig {
        return FilterModule.create_area_config(x, y, z, radius, dist);
    }
}
