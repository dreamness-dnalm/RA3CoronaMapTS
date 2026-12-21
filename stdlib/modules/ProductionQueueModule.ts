enum ProductionQueueItemTypeEnum { Object = "Object", Upgrade = "Upgrade" }

export namespace ProductionQueueModule {
    export function get_queues(unit_table: SystemUnitTable): [ProductionQueueInfo[], number] {
        LoggerModule.debug("ProductionQueueModule.get_queues", "start");
        if (type(unit_table) !== "table") {
            LoggerModule.error("ProductionQueueModule.get_queues", "unit_table must be a table, but " + type(unit_table) + " given");
        }
        const [queues, count] = ObjectGetProductionQueues(unit_table);
        LoggerModule.debug("ProductionQueueModule.get_queues", "end");
        return [queues, count];
    }
}
