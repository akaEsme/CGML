///
/// The vector module is the module that contains the Vec3 struct aimed at
/// computer graphics applications.
///
pub mod vec3 {
    use std::ops::{Add, AddAssign};

    #[derive(Debug, PartialEq, Clone)]
    pub struct Vec3 {
        /// The x component of the vector.
        pub x: f32,
        /// The y component of the vector.
        pub y: f32,
        /// The z component of the vector.
        pub z: f32,
    }

    impl Vec3 {
        ///
        /// The new() function returns a vector with x, y and z values set to the passed values.
        ///
        pub const fn new(x: f32, y: f32, z: f32) -> Vec3 {
            Vec3 { x: x, y: y, z: z }
        }

        pub const fn zero() -> Vec3 {
            Vec3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            }
        }

        ///
        /// The one() function returns a vector with x, y and z values set to 1.0
        ///
        pub const fn one() -> Vec3 {
            Vec3 {
                x: 1.0,
                y: 1.0,
                z: 1.0,
            }
        }

        ///
        /// The left() function returns a vector with the x value set to -1.0
        ///
        pub const fn left() -> Vec3 {
            Vec3 {
                x: -1.0,
                y: 0.0,
                z: 0.0,
            }
        }
        ///
        /// The right() function returns a vector with the x value set to 1.0
        ///
        pub const fn right() -> Vec3 {
            Vec3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            }
        }
        ///
        /// The up() function returns a vector with the y value set to 1.0
        ///
        pub const fn up() -> Vec3 {
            Vec3 {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            }
        }
        ///
        /// The down() function returns a vector with the y value set to -1.0
        ///
        pub const fn down() -> Vec3 {
            Vec3 {
                x: 0.0,
                y: -1.0,
                z: 0.0,
            }
        }
        ///
        /// The forward() function returns a vector with the z value set to 1.0
        ///
        pub const fn forward() -> Vec3 {
            Vec3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            }
        }
        ///
        /// The backward() function returns a vector with the z value set to -1.0
        ///
        pub const fn backward() -> Vec3 {
            Vec3 {
                x: 0.0,
                y: 0.0,
                z: -1.0,
            }
        }

        ///
        /// The length() function returns the length of the vector
        ///
        pub fn length(&self) -> f32 {
            f32::sqrt((self.x * self.x) + (self.y * self.y) + (self.z * self.z))
        }

        ///
        /// The normalize() function returns a normalized vector
        /// so that the length of the normalized array will be at all times 0.
        /// The function does NOT modify the original vector.
        ///
        pub fn normalize(&self) -> Vec3 {
            let length = self.length();

            Vec3 {
                x: self.x / length,
                y: self.y / length,
                z: self.z / length,
            }
        }

        ///
        /// The dot_product() function returns the dot product of the vector.
        /// It can be seen as the projection of the first vector in the second vector.
        /// It does NOT modify the original vectors.
        ///
        pub const fn dot_product(vec_1: &Vec3, vec_2: &Vec3) -> f32 {
            vec_1.x * vec_2.x + vec_1.y * vec_2.y + vec_1.z * vec_2.z
        }

        ///
        /// The cross_product() function returns the cross product of the vector.
        /// It can be seen as the creation of a vector that is perpendicular to the planes
        /// defined by the 2 input vectors.
        /// It does NOT modify the original vectors.
        ///
        pub const fn cross_product(vec_1: &Vec3, vec_2: &Vec3) -> Vec3 {
            let mut result = Vec3::zero();

            result.x = vec_1.y * vec_2.z + vec_1.z * vec_2.y;
            result.y = vec_1.z * vec_2.x + vec_1.x * vec_2.z;
            result.z = vec_1.x * vec_2.y + vec_1.y * vec_2.x;

            result
        }
    }
    impl From<[f32; 3]> for Vec3 {
        ///
        /// The from() function returns a Vec3 from an array of 3 floats
        ///
        fn from(value: [f32; 3]) -> Self {
            Vec3 {
                x: value[0],
                y: value[1],
                z: value[2],
            }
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
                x: self.x + rhs.x,
                y: self.y + rhs.y,
                z: self.z + rhs.z,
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
            self.x += rhs.x;
            self.y += rhs.y;
            self.z += rhs.z;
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
        let vec_1 = Vec3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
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
