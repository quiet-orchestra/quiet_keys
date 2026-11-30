
use serde::{Deserialize, Serialize};
use crate::geometry::{Angle, Point, Rect, angle_is_zero};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PhysicalLayout {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub metadata: String,
    pub switch_maps: Vec<SwitchMap>,
}

impl PhysicalLayout {
    pub fn get_switch_count(&self) -> usize {
        self.switch_maps.iter().count()
    }
    pub fn size(&self) -> (f32, f32) {
        let rect = self.get_rect();
        (rect.width, rect.height)
    }
    pub fn get_rect(&self) -> Rect {
        let mut points_option = None::<(Point,Point)>;
        for switch_map in self.switch_maps.iter(){
            let switch_rect = &switch_map.rect;
            if let Some(mut points) = points_option {
                points.0.x = if switch_rect.x < points.0.x { switch_rect.x } else { points.0.x };
                points.0.y = if switch_rect.y < points.0.y { switch_rect.y } else { points.0.y };
                points.1.x = if switch_rect.x2() > points.1.x { switch_rect.x2() } else { points.1.x };
                points.1.y = if switch_rect.y2() > points.1.y { switch_rect.y2() } else { points.1.y };
                points_option = Some(points);
            }
            else{
                points_option = Some((switch_rect.get_top_left(),switch_rect.get_bottom_right()));
            }
        }
        if let Some((point_one, point_two)) = points_option {
            return Rect::new(point_one, point_two);
        } 
        else { 
            return Rect::zero();//Should only be reached if there are no key switches
        }; 
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct SwitchMap {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub metadata: String, //Where you put things like switch type at least for now
    pub switch_id: u16,

    pub rect: Rect,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secondary_rect: Option<Rect>,
    #[serde(skip_serializing_if = "angle_is_zero")]
    pub angle: Angle<f32>,
    #[serde(skip_serializing_if = "is_false")]
    pub homing_nub: bool,
    // Possibly more to add
}

fn is_false(boolean: &bool) -> bool {
    !boolean
}

impl Default for SwitchMap {
    fn default() -> Self {
        SwitchMap { 
            metadata: "".to_string(), 
            switch_id: 0, 
            rect: Rect::default(), 
            secondary_rect: None, 
            angle: Angle::Turns(0.), 
            homing_nub: false, 
        }
    }
}