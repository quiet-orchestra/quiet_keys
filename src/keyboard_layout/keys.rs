use crate::{
    geometry::{Angle::Turns, Rect},
    KeyboardLayout, 
    firmware_collection::*, 
    key_output_collection::*,
    modifiers::*, physical_collection::*,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct KeyList {
    pub metadata: String,
    pub physical_metadata: String,
    pub firmware_metadata: String,
    pub key_output_metadata: String,
    pub keylist: Vec<Key>,
    pub modifier_list: ModifierList,
}

impl KeyList {
    pub fn into_keyboard(self) -> KeyboardLayout {
        let modifier_list = self.modifier_list;

        let (mut switch_maps, mut hid_keycode_maps, mut key_output_maps) =
            (Vec::new(), Vec::new(), Vec::new());
        for key in self.keylist {
            switch_maps.push(key.switch_map);
            let (additional_hid_keycode_maps, additional_key_output_maps): (Vec<HIDKeycodeMap>,Vec<KeyOutputMap>) = key.hid_keycode_key_output_map_pairs.into_iter().flatten().unzip();
            hid_keycode_maps.extend(additional_hid_keycode_maps);
            key_output_maps.extend(additional_key_output_maps);
        }
        let (physical_layout, firmware_layout, key_output_layout) = (
            PhysicalLayout {
                metadata: self.physical_metadata,
                switch_maps,
            },
            FirmwareLayout {
                metadata: self.firmware_metadata,
                hid_keycode_maps,
            },
            KeyOutputLayout {
                metadata: self.key_output_metadata,
                key_output_maps,
                modifier_list,
            },
        );
        KeyboardLayout {
            metadata: self.metadata,
            physical_layout,
            firmware_layout,
            key_output_layout,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Key {
    pub switch_map: SwitchMap,
    pub hid_keycode_key_output_map_pairs: [Option<(HIDKeycodeMap, KeyOutputMap)>;16],
}

impl Key {
    pub fn quick_key(
        key_output: KeyOutput,
        rect: Rect,
        switch_id: u16,
        keycode: HIDKeycode,
    ) -> Self {
        Key {
            switch_map: SwitchMap {
                metadata: "".to_string(),
                switch_id,
                rect,
                secondary_rect: None,
                angle: Turns(0.),
                homing_nub: false,
            },
            hid_keycode_key_output_map_pairs: [
                Some(
                    ( HIDKeycodeMap {
                        switch_id,
                        keycode,
                        layer: 0,
                    },
                    KeyOutputMap {
                        keycode,
                        key_output,
                    })
                ),
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
            ],
        }
    }
}
