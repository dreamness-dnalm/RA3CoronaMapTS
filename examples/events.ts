let deliveries = 0;
let delayed = 0;

function receive(event: MapEvent): void {
    if (event.event_type === "wave") {
        deliveries = deliveries + 1;
        if (deliveries === 1) {
            EventSys.emit("wave", nil, nil);
        }
    }
}
function later(): void {
    delayed = delayed + 1;
}

const subscription = EventSys.subscribe("wave", receive);
EventSys.emit("wave", nil, nil);
SchedulerModule.delay_call(later, 2, nil);
frame {
    if (GetFrame() === 1) {
        assert(deliveries === 1);
    } else if (GetFrame() === 2) {
        assert(deliveries === 2);
        EventSys.unsubscribe(subscription);
        EventSys.emit("wave", nil, nil);
    } else {
        assert(deliveries === 2);
    }
    if (GetFrame() < 3) {
        assert(delayed === 0);
    } else {
        assert(delayed === 1);
    }
}
