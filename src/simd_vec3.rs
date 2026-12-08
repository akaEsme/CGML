/*
/// SIMD implementation of the Vector3 struct, deprecated because it seems slower than the non SIMD equivalent

#[deprecated]
pub mod simd_vec3 {
    use wide::f32x4;

    #[derive(Debug, Clone, PartialEq)]
    #[deprecated]
    pub struct Vec3 {
        vector: f32x4,
    }

    impl Vec3 {
        pub fn new() -> Vec3 {
            Vec3 {
                vector: f32x4::splat(0.0),
            }
        }
        pub fn x(&self) -> f32 {
            self.vector.as_array()[0]
        }
        pub fn y(&self) -> f32 {
            self.vector.as_array()[1]
        }
        pub fn z(&self) -> f32 {
            self.vector.as_array()[2]
        }

        pub fn translate(&mut self, vec_2: &Vec3) -> &Self {
            self.vector += vec_2.vector;
            self
        }
        pub fn length(&self) -> f32 {
            self.vector
                .clone()
                .powf_simd([2.0; 4].into())
                .reduce_add()
                .sqrt()
        }
    }
    impl From<[f32; 3]> for Vec3 {
        fn from(value: [f32; 3]) -> Self {
            let vec: f32x4 = [value[0], value[1], value[2], 0.0].into();
            Vec3 { vector: vec }
        }
    }
}

#[cfg(test)]
pub mod tests {
    use crate::simd_vec3::vec3::Vec3;

    #[test]
    pub fn vec3_initialization() {
        let vec3 = Vec3::new();
        assert_eq!(vec3.x(), 0.0);
        assert_eq!(vec3.y(), 0.0);
        assert_eq!(vec3.z(), 0.0);
    }

    #[test]
    pub fn vec3_translation() {
        let mut vec_3 = Vec3::new();
        let vec_2 = Vec3::from([1.0, 2.0, 3.0]);

        vec_3.translate(&vec_2);

        assert_eq!(vec_3.x(), 1.0);
        assert_eq!(vec_3.y(), 2.0);
        assert_eq!(vec_3.z(), 3.0);
    }

    #[test]
    pub fn vec3_length() {
        let vec = Vec3::from([1.0, 1.0, 1.0]);
        assert_eq!(vec.length(), f32::sqrt(3.0));
    }
    #[test]
    pub fn one_hundred_million_translations_vec3() {
        let mut vec_1 = Vec3::new();
        let vec_2 = Vec3::from([1.0, 1.0, 1.0]);

        for i in 0..100000000 {
            vec_1.translate(&vec_2);
        }
    }
    #[test]
    pub fn one_hundred_million_length_vec3() {
        let vec_1 = Vec3::from([1.0; 3]);

        for _i in 0..100000000 {
            vec_1.length();
        }
    }
}
 */
