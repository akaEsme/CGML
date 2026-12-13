///
/// The vector module is the module that contains the Vec3 struct aimed at
/// computer graphics applications.
///
pub mod vec3 {
    use std::ops::{Add, AddAssign};

    #[derive(Debug, PartialEq, Clone)]
    pub struct Vec3 {
        array: [f32; 3],
    }

    impl Vec3 {
        ///
        /// The new() function returns a vector with x, y and z values set to the passed values.
        ///
        pub const fn new(x: f32, y: f32, z: f32) -> Vec3 {
            Vec3 { array: [x, y, z] }
        }

        pub const fn zero() -> Vec3 {
            Vec3 { array: [0.0; 3] }
        }

        ///
        /// The one() function returns a vector with x, y and z values set to 1.0
        ///
        pub const fn one() -> Vec3 {
            Vec3 { array: [1.0; 3] }
        }

        ///
        /// The left() function returns a vector with the x value set to -1.0
        ///
        pub const fn left() -> Vec3 {
            Vec3 {
                array: [-1.0, 0.0, 0.0],
            }
        }
        ///
        /// The right() function returns a vector with the x value set to 1.0
        ///
        pub const fn right() -> Vec3 {
            Vec3 {
                array: [1.0, 0.0, 0.0],
            }
        }
        ///
        /// The up() function returns a vector with the y value set to 1.0
        ///
        pub const fn up() -> Vec3 {
            Vec3 {
                array: [0.0, 1.0, 0.0],
            }
        }
        ///
        /// The down() function returns a vector with the y value set to -1.0
        ///
        pub const fn down() -> Vec3 {
            Vec3 {
                array: [0.0, -1.0, 0.0],
            }
        }
        ///
        /// The forward() function returns a vector with the z value set to 1.0
        ///
        pub const fn forward() -> Vec3 {
            Vec3 {
                array: [0.0, 0.0, 1.0],
            }
        }
        ///
        /// The backward() function returns a vector with the z value set to -1.0
        ///
        pub const fn backward() -> Vec3 {
            Vec3 {
                array: [0.0, 0.0, -1.0],
            }
        }

        pub const fn x(&self) -> f32 {
            self.array[0]
        }
        pub const fn y(&self) -> f32 {
            self.array[1]
        }
        pub const fn z(&self) -> f32 {
            self.array[2]
        }
        pub const fn mut_x(&mut self) -> &mut f32 {
            &mut self.array[0]
        }
        pub const fn mut_y(&mut self) -> &mut f32 {
            &mut self.array[1]
        }
        pub const fn mut_z(&mut self) -> &mut f32 {
            &mut self.array[2]
        }
        pub const fn get_array(&self) -> &[f32; 3] {
            &self.array
        }
        pub const fn get_mut_array(&mut self) -> &mut [f32; 3] {
            &mut self.array
        }

        ///
        /// The length() function returns the length of the vector
        ///
        pub fn length(&self) -> f32 {
            f32::sqrt((self.x() * self.x()) + (self.y() * self.y()) + (self.z() * self.z()))
        }

        ///
        /// The normalize() function returns a normalized vector
        /// so that the length of the normalized array will be at all times 0.
        /// The function does NOT modify the original vector.
        ///
        pub fn normalize(&self) -> Vec3 {
            let length = self.length();

            Vec3 {
                array: [self.x() / length, self.y() / length, self.z() / length],
            }
        }

        ///
        /// The dot_product() function returns the dot product of the vector.
        /// It can be seen as the projection of the first vector in the second vector.
        /// It does NOT modify the original vectors.
        ///
        pub fn dot_product(vec_1: &Vec3, vec_2: &Vec3) -> f32 {
            vec_1.x() * vec_2.x() + vec_1.y() * vec_2.y() + vec_1.z() * vec_2.z()
        }

        ///
        /// The cross_product() function returns the cross product of the vector.
        /// It can be seen as the creation of a vector that is perpendicular to the planes
        /// defined by the 2 input vectors.
        /// It does NOT modify the original vectors.
        ///
        pub fn cross_product(vec_1: &Vec3, vec_2: &Vec3) -> Vec3 {
            let x = vec_1.y() * vec_2.z() + vec_1.z() * vec_2.y();
            let y = vec_1.z() * vec_2.x() + vec_1.x() * vec_2.z();
            let z = vec_1.x() * vec_2.y() + vec_1.y() * vec_2.x();

            Vec3::new(x, y, z)
        }
    }
    impl From<[f32; 3]> for Vec3 {
        ///
        /// The from() function returns a Vec3 from an array of 3 floats
        ///
        fn from(value: [f32; 3]) -> Self {
            Vec3 { array: value }
        }
    }
    impl Add for Vec3 {
        type Output = Vec3;
        ///
        /// The add() or '+' function translates the vector by the input vector.
        /// It does NOT modify the input vector and returns the translated vector.
        ///
        fn add(self, rhs: Self) -> Vec3 {
            Vec3 {
                array: [self.x() + rhs.x(), self.y() + rhs.y(), self.z() + rhs.z()],
            }
        }
    }
    impl AddAssign for Vec3 {
        ///
        /// The add_assign() function translates the vector by the input vector.
        /// It DOES modify the input vector, so use the clone() function
        /// in case you don't want the original vector to be modified.
        ///
        fn add_assign(&mut self, rhs: Self) {
            *self.mut_x() += rhs.x();
            *self.mut_y() += rhs.y();
            *self.mut_z() += rhs.z();
        }
    }
}

#[cfg(test)]
pub mod tests {
    use crate::Vec3;

    #[test]
    fn vector_initialization() {
        let zero = Vec3::zero();
        let one = Vec3::one();
        let left = Vec3::left();
        let right = Vec3::right();
        let up = Vec3::up();
        let down = Vec3::down();
        let forward = Vec3::forward();
        let backward = Vec3::backward();

        let vec = Vec3::new(10.0, 20.0, 30.0);
        let vec_1 = Vec3::from([0.0; 3]);
        let vec_2 = Vec3::from([0.0; 3]);

        assert_eq!(zero, [0.0; 3].into());
        assert_eq!(one, [1.0; 3].into());
        assert_eq!(left, [-1.0, 0.0, 0.0].into());
        assert_eq!(right, [1.0, 0.0, 0.0].into());
        assert_eq!(up, [0.0, 1.0, 0.0].into());
        assert_eq!(down, [0.0, -1.0, 0.0].into());
        assert_eq!(forward, [0.0, 0.0, 1.0].into());
        assert_eq!(backward, [0.0, 0.0, -1.0].into());

        assert_eq!(vec, [10.0, 20.0, 30.0].into());
        assert_eq!(vec_1, [0.0; 3].into());
        assert_eq!(vec_2, [0.0; 3].into());
    }
    #[test]
    fn vector_translation() {
        let mut vec_1 = Vec3::zero();
        let vec_2 = Vec3::new(1.0, 2.0, 3.0);

        vec_1 += vec_2;

        assert_eq!(vec_1, Vec3::new(1.0, 2.0, 3.0));
    }
    #[test]
    fn vector_length() {
        let vec_1 = Vec3::from([1.0; 3]);

        assert_eq!(Vec3::length(&vec_1), f32::sqrt(3.0));
    }
    #[test]
    fn normalize() {
        let vec_1 = Vec3::from([1.0; 3]);

        assert_eq!(vec_1.normalize(), [f32::sqrt(1.0 / 3.0); 3].into());
        /*
        assert_eq!(vec_1.normalize().x, f32::sqrt(1.0 / 3.0));
        assert_eq!(vec_1.normalize().y, f32::sqrt(1.0 / 3.0));
        assert_eq!(vec_1.normalize().z, f32::sqrt(1.0 / 3.0));
         */
    }
    #[test]
    fn dot_product() {
        let vec_1 = Vec3::from([0.0, 1.0, 0.0]);
        let vec_2 = Vec3::from([1.0, 0.0, 0.0]);

        assert_eq!(Vec3::dot_product(&vec_1, &vec_2), 0.0);
    }

    #[test]
    fn cross_product() {
        let vec_1 = Vec3::new(1.0, 0.0, 0.0);
        let vec_2 = Vec3::new(0.0, 1.0, 0.0);

        let cross_product = Vec3::cross_product(&vec_1, &vec_2);
        assert_eq!(cross_product, Vec3::new(0.0, 0.0, 1.0));
    }
    #[test]
    fn get_array() {
        let vec_1 = Vec3::new(10.0, 1.0, 2.0);

        for i in 0..3 {
            match i {
                0 => assert_eq!(vec_1.x(), vec_1.get_array()[i]),
                1 => assert_eq!(vec_1.y(), vec_1.get_array()[i]),
                2 => assert_eq!(vec_1.z(), vec_1.get_array()[i]),
                _ => unreachable!(),
            }
        }
    }
    #[test]
    fn get_mut_array() {
        let mut vec_1 = Vec3::new(10.0, 5.0, 10.0);
        let array = vec_1.get_mut_array();

        for i in 0..3 {
            array[i] = f32::from(i as i16);
        }

        assert_eq!(vec_1.x(), 0.0);
        assert_eq!(vec_1.y(), 1.0);
        assert_eq!(vec_1.z(), 2.0);

        assert_ne!(vec_1.x(), 10.0);
        assert_ne!(vec_1.y(), 5.0);
        assert_ne!(vec_1.z(), 10.0);

        /*
        assert_eq!(array[0].clone(), 0.0);
        assert_eq!(array[1].clone(), 1.0);
        assert_eq!(array[2].clone(), 2.0);
        */
    }
    /*
    #[test]
    fn one_hundred_million_translations() {
        let mut vec_1 = Vec3::new(0.0, 0.0, 0.0);
        let vec_2 = Vec3::new(1.0, 1.0, 1.0);
        for _i in 0..100000000 {
            vec_1 += vec_2.clone();
        }
    }
    #[test]
    pub fn one_hundred_million_length() {
        let mut vec_1 = Vec3::zero();
        vec_1 += Vec3::new(1.0, 1.0, 1.0);

        for _i in 0..100000000 {
            vec_1.length();
        }
    }
     */
}
