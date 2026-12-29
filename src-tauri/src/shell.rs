pub trait ShellActions: Send + Sync {
    fn panel_opened(&self);
    fn panel_closed(&self);
    fn refresh(&self);
    fn quit(&self);
}
