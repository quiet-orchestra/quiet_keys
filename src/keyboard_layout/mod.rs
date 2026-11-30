//Keyboard Layout rs
//Created by Quiet Orchestra
//Licensed under MPL-2.0

pub use serde::{Deserialize, Serialize};

use crate::firmware_collection::FirmwareLayout;
use crate::geometry::Rect;
use crate::key_output_collection::KeyOutputLayout;
use crate::keys::{Key, KeyList};
use crate::modifiers::ModifierList;
use crate::physical_collection::PhysicalLayout;

//Exports
pub mod premade_layouts;
pub mod builder;
pub mod labels;
pub mod modifiers;
pub mod keys;
pub mod physical_collection;
pub mod firmware_collection;
pub mod key_output_collection;
pub mod geometry;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct KeyboardLayout {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub metadata: String,
    pub physical_layout: PhysicalLayout,
    pub firmware_layout: FirmwareLayout,
    pub key_output_layout: KeyOutputLayout,
}

impl KeyboardLayout {
    pub fn get_switch_count(&self) -> usize {
        self.physical_layout.get_switch_count()
    }
    pub fn size(&self) -> (f32,f32){
        self.physical_layout.size()
    }
    pub fn get_rect(&self) -> Rect {
        self.physical_layout.get_rect()
    }
    pub fn to_keylist(self) -> KeyList {
        let KeyboardLayout{
            metadata, 
            physical_layout, 
            firmware_layout, 
            key_output_layout
        } = self;

        let ( 
            physical_metadata, 
            firmware_metadata, 
            key_output_metadata 
        ) = ( 
            physical_layout.metadata.to_owned(), 
            firmware_layout.metadata.to_owned(), 
            key_output_layout.metadata.to_owned(), 
        );

        let mut keylist= Vec::new();
        let modifier_list = key_output_layout.modifier_list.to_owned();
        for switch_map in physical_layout.switch_maps {
            let switch_id = switch_map.switch_id;
            let hid_keycode_maps= firmware_layout.get_maps_from_id(switch_id);
            
            let mut key_output_maps = Vec::new();
            for hid_keycode_map in hid_keycode_maps.clone() {
                let key_output_map_option = key_output_layout.get_map_from_key_code(hid_keycode_map.keycode);
                if let Some(key_output_map) = key_output_map_option {
                    key_output_maps.push(key_output_map);
                }
            }
            let key = Key{
                switch_map,
                hid_keycode_maps,
                key_output_maps,
            };
            keylist.push(key);
        }
        KeyList { 
            metadata: metadata.to_owned(),
            physical_metadata, 
            firmware_metadata, 
            key_output_metadata, 
            keylist, 
            modifier_list, 
        }
    }
}

//Serializer skip functions
fn is_default<T: Default + PartialEq>(value: &T) -> bool {
    value == &T::default()
}


