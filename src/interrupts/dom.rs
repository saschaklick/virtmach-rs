use crate::{ RuntimeError, VirtMach, interrupts::{ SoftInterrupt, SoftInterruptFunction } };

pub const NAME: &str = "dom";

pub const INDEX: u8 = 10;

#[allow(dead_code)]
pub static FUNCTIONS: [SoftInterruptFunction; 27] = [
    // Tree
    SoftInterruptFunction { no:  0, name: "find_by_id",     arguments: 1, returns: 1, help: "Find node by id (db_index)->(node_idx), NODE_MAX if none" },
    SoftInterruptFunction { no:  1, name: "get_child",      arguments: 1, returns: 1, help: "Get first child (node_idx)->(child_idx), NODE_MAX if none" },
    SoftInterruptFunction { no:  2, name: "get_sibling",    arguments: 1, returns: 1, help: "Get next sibling (node_idx)->(sibling_idx), NODE_MAX if none" },
    SoftInterruptFunction { no:  3, name: "set_child",      arguments: 2, returns: 0, help: "Set first child (parent_idx,child_idx)->()" },
    SoftInterruptFunction { no:  4, name: "set_sibling",    arguments: 2, returns: 0, help: "Set next sibling (node_idx,sibling_idx)->()" },
    SoftInterruptFunction { no:  5, name: "remove_child",   arguments: 1, returns: 0, help: "Detach first child (parent_idx)->()" },
    SoftInterruptFunction { no:  6, name: "remove_sibling", arguments: 1, returns: 0, help: "Detach next sibling (node_idx)->()" },
    SoftInterruptFunction { no:  7, name: "remove",         arguments: 1, returns: 0, help: "Remove node (node_idx)->()" },
    // Content
    SoftInterruptFunction { no:  8, name: "set_content",    arguments: 2, returns: 0, help: "Set text content (node_idx,db_index)->()" },
    SoftInterruptFunction { no:  9, name: "set_id",         arguments: 2, returns: 0, help: "Set node id (node_idx,db_index)->()" },
    // Layout
    SoftInterruptFunction { no: 10, name: "set_size",       arguments: 3, returns: 0, help: "Set size (node_idx,w,h)->()" },
    SoftInterruptFunction { no: 11, name: "get_size",       arguments: 1, returns: 2, help: "Get size (node_idx)->(w,h)" },
    SoftInterruptFunction { no: 12, name: "set_padding",    arguments: 5, returns: 0, help: "Set padding (node_idx,n,e,s,w)->()" },
    SoftInterruptFunction { no: 13, name: "set_margin",     arguments: 5, returns: 0, help: "Set margin (node_idx,n,e,s,w)->()" },
    SoftInterruptFunction { no: 14, name: "set_border",     arguments: 2, returns: 0, help: "Set border (node_idx,border_idx)->()" },
    SoftInterruptFunction { no: 15, name: "set_flex",       arguments: 3, returns: 0, help: "Set flex (node_idx,flex_w,flex_h)->()" },
    SoftInterruptFunction { no: 16, name: "set_direction",  arguments: 2, returns: 0, help: "Set direction [0=horizontal 1=vertical] (node_idx,direction)->()" },
    SoftInterruptFunction { no: 17, name: "set_alignment",  arguments: 2, returns: 0, help: "Set alignment [0=start 1=center 2=end 3=stretch] (node_idx,alignment)->()" },
    SoftInterruptFunction { no: 18, name: "set_visibility", arguments: 2, returns: 0, help: "Set visibility [0=hidden 1=visible] (node_idx,visible)->()" },
    SoftInterruptFunction { no: 19, name: "get_visibility", arguments: 1, returns: 1, help: "Get visibility (node_idx)->(visible)" },
    // Rendered position (after the last layout pass)
    SoftInterruptFunction { no: 20, name: "get_area",       arguments: 1, returns: 4, help: "Get rendered area (node_idx)->(x,y,w,h)" },
    // DOM
    SoftInterruptFunction { no: 21, name: "new_node",       arguments: 0, returns: 1, help: "Allocate an unused node ()->(node_idx), NODE_MAX if none left" },
    SoftInterruptFunction { no: 22, name: "reload",         arguments: 0, returns: 0, help: "Request layout/render pass ()->()" },
    SoftInterruptFunction { no: 23, name: "clear",          arguments: 0, returns: 0, help: "Remove all nodes ()->()" },
    // Pages (media.get_page), replaces the DOM content and requests a reload
    SoftInterruptFunction { no: 24, name: "load_page",      arguments: 1, returns: 1, help: "Load page by index (page_idx)->(ok), ok=0 if page not found" },
    SoftInterruptFunction { no: 25, name: "load_page_by_id",arguments: 1, returns: 1, help: "Load page by name (db_index)->(ok), ok=0 if page not found" },
    // Rendering
    SoftInterruptFunction { no: 26, name: "render",         arguments: 0, returns: 0, help: "Render the changed DOM to the screen, layouts first if a reload was requested ()->()" },
];

pub struct Interrupt {}

impl SoftInterrupt for Interrupt {
    fn name(&self) -> &str {
        return NAME;
    }

    #[cfg(feature = "compile")]
    fn functions(&self) -> &'static [SoftInterruptFunction<'static>] where Self:Sized {
        return &FUNCTIONS;
    }
    
    fn call(&mut self, vm: &mut VirtMach) {
        let op = vm.stack_pop();
        match op {
            0 => { let _db_index = vm.stack_pop(); vm.stack_push(0); vm.error = RuntimeError::UnimplementedInterruptFunc(NAME, op as u8); }
            1 | 2 => { let _node_idx = vm.stack_pop(); vm.stack_push(0); vm.error = RuntimeError::UnimplementedInterruptFunc(NAME, op as u8); }
            3 | 4 | 8 | 9 | 16 | 17 | 18 => { let (_a, _b) = (vm.stack_pop(), vm.stack_pop()); vm.error = RuntimeError::UnimplementedInterruptFunc(NAME, op as u8); }            
            14 => { let (_node_idx, _border_idx) = (vm.stack_pop(), vm.stack_pop()); vm.error = RuntimeError::UnimplementedInterruptFunc(NAME, op as u8); }
            5 | 6 | 7 => { let _node_idx = vm.stack_pop(); vm.error = RuntimeError::UnimplementedInterruptFunc(NAME, op as u8); }
            10 | 15 => { let (_node_idx, _a, _b) = (vm.stack_pop(), vm.stack_pop(), vm.stack_pop()); vm.error = RuntimeError::UnimplementedInterruptFunc(NAME, op as u8); }
            11 => { let _node_idx = vm.stack_pop(); vm.stack_push(0); vm.stack_push(0); vm.error = RuntimeError::UnimplementedInterruptFunc(NAME, op as u8); }
            12 | 13 => { let (_node_idx, _n, _e, _s, _w) = (vm.stack_pop(), vm.stack_pop(), vm.stack_pop(), vm.stack_pop(), vm.stack_pop()); vm.error = RuntimeError::UnimplementedInterruptFunc(NAME, op as u8); }
            24 | 25 => { let _page_idx_or_db_index = vm.stack_pop(); vm.stack_push(0); vm.error = RuntimeError::UnimplementedInterruptFunc(NAME, op as u8); }
            19 => { let _node_idx = vm.stack_pop(); vm.stack_push(0); vm.error = RuntimeError::UnimplementedInterruptFunc(NAME, op as u8); }
            20 => { let _node_idx = vm.stack_pop(); for _ in 0..4 { vm.stack_push(0); } vm.error = RuntimeError::UnimplementedInterruptFunc(NAME, op as u8); }
            21 => { vm.stack_push(0); vm.error = RuntimeError::UnimplementedInterruptFunc(NAME, op as u8); }
            22 | 23 | 26 => { vm.error = RuntimeError::UnimplementedInterruptFunc(NAME, op as u8); }
            _ => { vm.error = RuntimeError::UnimplementedInterruptFunc(NAME, op as u8); }
        }
    }
}
