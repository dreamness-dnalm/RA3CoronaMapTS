export namespace UnitAttachModule {
    export function get_attachers(handle: SystemUnitTable | number): [SystemUnitTable[], number] {
        return ObjectGetAttachers(handle);
    }
    export function get_attachee(handle: SystemUnitTable | number): [SystemUnitTable[], number] {
        return ObjectGetAttachees(handle);
    }
    export function attach_to_object(id: number, target: number): void {
        exObjectAttachToObject(id, target);
    }
}
