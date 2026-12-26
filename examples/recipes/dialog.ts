const promptId = DialogModule.get_auto_dialog_id();
function selected(event: MapEvent): void {
    if (event.source === promptId) {
        print("choice received", promptId);
    }
}
EventSys.subscribe(EventSys_EventType.DIALOG_CHOICE_CLICK, selected);
EventSys.take_over_engine_event(EventSys_EventType.DIALOG_CHOICE_CLICK, true);
DialogModule.show_choice_dialog(promptId, "Deploy?", ["Yes", "No"], PlayerEnum.Player_1);
