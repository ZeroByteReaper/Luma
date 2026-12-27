//! A single Direct2D Gaussian blur node for a Windows composition effect brush.
//! Composition animates "Blur.BlurAmount" without rebuilding the effect graph.
use std::sync::Mutex;
use windows::{
    core::{implement, Interface, Result, GUID, HSTRING, PCWSTR},
    Foundation::{IPropertyValue, PropertyValue},
    Graphics::Effects::{
        IGraphicsEffect, IGraphicsEffectSource, IGraphicsEffectSource_Impl, IGraphicsEffect_Impl,
    },
    Win32::{
        Foundation::{E_BOUNDS, E_FAIL, E_INVALIDARG, E_POINTER},
        Graphics::Direct2D::{
            CLSID_D2D1GaussianBlur, Common::D2D1_BORDER_MODE_HARD,
            D2D1_GAUSSIANBLUR_OPTIMIZATION_BALANCED, D2D1_GAUSSIANBLUR_PROP_BORDER_MODE,
            D2D1_GAUSSIANBLUR_PROP_OPTIMIZATION, D2D1_GAUSSIANBLUR_PROP_STANDARD_DEVIATION,
        },
        System::WinRT::Graphics::Direct2D::{
            IGraphicsEffectD2D1Interop, IGraphicsEffectD2D1Interop_Impl,
            GRAPHICS_EFFECT_PROPERTY_MAPPING, GRAPHICS_EFFECT_PROPERTY_MAPPING_DIRECT,
        },
    },
    UI::Composition::CompositionEffectSourceParameter,
};

const AMOUNT: u32 = D2D1_GAUSSIANBLUR_PROP_STANDARD_DEVIATION.0 as u32;
const OPTIMIZATION: u32 = D2D1_GAUSSIANBLUR_PROP_OPTIMIZATION.0 as u32;
const BORDER: u32 = D2D1_GAUSSIANBLUR_PROP_BORDER_MODE.0 as u32;

#[implement(IGraphicsEffect, IGraphicsEffectSource, IGraphicsEffectD2D1Interop)]
struct Gaussian {
    name: Mutex<HSTRING>,
    source: CompositionEffectSourceParameter,
    amount: f32,
}

pub fn effect(source: &CompositionEffectSourceParameter, amount: f32) -> Result<IGraphicsEffect> {
    if !(0.0..=250.0).contains(&amount) {
        return Err(E_INVALIDARG.into());
    }
    Ok(Gaussian {
        name: Mutex::new(HSTRING::from("Blur")),
        source: source.clone(),
        amount,
    }
    .into())
}

impl IGraphicsEffectSource_Impl for Gaussian_Impl {}

impl IGraphicsEffect_Impl for Gaussian_Impl {
    fn Name(&self) -> Result<HSTRING> {
        Ok(self.name.lock().map_err(|_| E_FAIL)?.clone())
    }
    fn SetName(&self, name: &HSTRING) -> Result<()> {
        *self.name.lock().map_err(|_| E_FAIL)? = name.clone();
        Ok(())
    }
}

impl IGraphicsEffectD2D1Interop_Impl for Gaussian_Impl {
    fn GetEffectId(&self) -> Result<GUID> {
        Ok(CLSID_D2D1GaussianBlur)
    }
    fn GetNamedPropertyMapping(
        &self,
        name: &PCWSTR,
        index: *mut u32,
        mapping: *mut GRAPHICS_EFFECT_PROPERTY_MAPPING,
    ) -> Result<()> {
        if name.is_null() || index.is_null() || mapping.is_null() {
            return Err(E_POINTER.into());
        }
        // The compositor supplies a NUL-terminated name and two out parameters.
        let key = unsafe { name.to_string() }.map_err(|_| E_INVALIDARG)?;
        let property = match key.as_str() {
            "BlurAmount" => AMOUNT,
            "Optimization" => OPTIMIZATION,
            "BorderMode" => BORDER,
            _ => return Err(E_INVALIDARG.into()),
        };
        unsafe {
            index.write(property);
            mapping.write(GRAPHICS_EFFECT_PROPERTY_MAPPING_DIRECT);
        }
        Ok(())
    }
    fn GetPropertyCount(&self) -> Result<u32> {
        Ok(3)
    }
    fn GetProperty(&self, index: u32) -> Result<IPropertyValue> {
        match index {
            AMOUNT => PropertyValue::CreateSingle(self.amount)?,
            OPTIMIZATION => {
                PropertyValue::CreateUInt32(D2D1_GAUSSIANBLUR_OPTIMIZATION_BALANCED.0 as u32)?
            }
            BORDER => PropertyValue::CreateUInt32(D2D1_BORDER_MODE_HARD.0 as u32)?,
            _ => return Err(E_BOUNDS.into()),
        }
        .cast()
    }
    fn GetSourceCount(&self) -> Result<u32> {
        Ok(1)
    }
    fn GetSource(&self, index: u32) -> Result<IGraphicsEffectSource> {
        if index != 0 {
            return Err(E_BOUNDS.into());
        }
        self.source.cast()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::{
        core::w,
        Win32::System::WinRT::{RoInitialize, RoUninitialize, RO_INIT_SINGLETHREADED},
    };

    #[test]
    fn blur_amount_maps_to_the_scalar_standard_deviation() -> Result<()> {
        // Exercise the projected COM interfaces without a compositor or window.
        unsafe { RoInitialize(RO_INIT_SINGLETHREADED)? };
        let result = (|| {
            let source = CompositionEffectSourceParameter::Create(&HSTRING::from("Source"))?;
            let node = effect(&source, 9.5)?;
            assert_eq!(node.Name()?, "Blur");
            let api: IGraphicsEffectD2D1Interop = node.cast()?;
            let mut index = u32::MAX;
            let mut mapping = GRAPHICS_EFFECT_PROPERTY_MAPPING::default();
            unsafe {
                api.GetNamedPropertyMapping(w!("BlurAmount"), &mut index, &mut mapping)?;
                assert_eq!(mapping, GRAPHICS_EFFECT_PROPERTY_MAPPING_DIRECT);
                assert_eq!(index, AMOUNT);
                assert_eq!(api.GetProperty(index)?.GetSingle()?, 9.5);
                assert_eq!(api.GetProperty(BORDER)?.GetUInt32()?, 1);
                assert_eq!(api.GetSourceCount()?, 1);
                assert!(api.GetSource(1).is_err());
            }
            assert!(effect(&source, f32::NAN).is_err());
            Ok(())
        })();
        unsafe { RoUninitialize() };
        result
    }
}
