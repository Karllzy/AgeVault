// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'vault.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$DecryptWith {

 String get field0;
/// Create a copy of DecryptWith
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$DecryptWithCopyWith<DecryptWith> get copyWith => _$DecryptWithCopyWithImpl<DecryptWith>(this as DecryptWith, _$identity);



@override
bool operator ==(Object other) {
  final _this = this as DecryptWith;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is DecryptWith&&(identical(other.field0, _this.field0) || other.field0 == _this.field0));
}


@override
int get hashCode {
  final _this = this as DecryptWith;
  return Object.hash(runtimeType,_this.field0);
}

@override
String toString() {
  final _this = this as DecryptWith;
  return 'DecryptWith(field0: ${_this.field0})';
}


}

/// @nodoc
abstract mixin class $DecryptWithCopyWith<$Res>  {
  factory $DecryptWithCopyWith(DecryptWith value, $Res Function(DecryptWith) _then) = _$DecryptWithCopyWithImpl;
@useResult
$Res call({
 String field0
});




}
/// @nodoc
class _$DecryptWithCopyWithImpl<$Res>
    implements $DecryptWithCopyWith<$Res> {
  _$DecryptWithCopyWithImpl(this._self, this._then);

  final DecryptWith _self;
  final $Res Function(DecryptWith) _then;

/// Create a copy of DecryptWith
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? field0 = null,}) {
  return _then(_self.copyWith(
field0: null == field0 ? _self.field0 : field0 // ignore: cast_nullable_to_non_nullable
as String,
  ));
}

}


/// Adds pattern-matching-related methods to [DecryptWith].
extension DecryptWithPatterns on DecryptWith {
/// A variant of `map` that fallback to returning `orElse`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( DecryptWith_Passphrase value)?  passphrase,TResult Function( DecryptWith_Identity value)?  identity,required TResult orElse(),}){
final _that = this;
switch (_that) {
case DecryptWith_Passphrase() when passphrase != null:
return passphrase(_that);case DecryptWith_Identity() when identity != null:
return identity(_that);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// Callbacks receives the raw object, upcasted.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case final Subclass2 value:
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( DecryptWith_Passphrase value)  passphrase,required TResult Function( DecryptWith_Identity value)  identity,}){
final _that = this;
switch (_that) {
case DecryptWith_Passphrase():
return passphrase(_that);case DecryptWith_Identity():
return identity(_that);}
}
/// A variant of `map` that fallback to returning `null`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( DecryptWith_Passphrase value)?  passphrase,TResult? Function( DecryptWith_Identity value)?  identity,}){
final _that = this;
switch (_that) {
case DecryptWith_Passphrase() when passphrase != null:
return passphrase(_that);case DecryptWith_Identity() when identity != null:
return identity(_that);case _:
  return null;

}
}
/// A variant of `when` that fallback to an `orElse` callback.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function( String field0)?  passphrase,TResult Function( String field0)?  identity,required TResult orElse(),}) {final _that = this;
switch (_that) {
case DecryptWith_Passphrase() when passphrase != null:
return passphrase(_that.field0);case DecryptWith_Identity() when identity != null:
return identity(_that.field0);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// As opposed to `map`, this offers destructuring.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case Subclass2(:final field2):
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function( String field0)  passphrase,required TResult Function( String field0)  identity,}) {final _that = this;
switch (_that) {
case DecryptWith_Passphrase():
return passphrase(_that.field0);case DecryptWith_Identity():
return identity(_that.field0);}
}
/// A variant of `when` that fallback to returning `null`
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function( String field0)?  passphrase,TResult? Function( String field0)?  identity,}) {final _that = this;
switch (_that) {
case DecryptWith_Passphrase() when passphrase != null:
return passphrase(_that.field0);case DecryptWith_Identity() when identity != null:
return identity(_that.field0);case _:
  return null;

}
}

}

/// @nodoc


class DecryptWith_Passphrase extends DecryptWith {
  const DecryptWith_Passphrase(this.field0): super._();
  

@override final  String field0;

/// Create a copy of DecryptWith
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$DecryptWith_PassphraseCopyWith<DecryptWith_Passphrase> get copyWith => _$DecryptWith_PassphraseCopyWithImpl<DecryptWith_Passphrase>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is DecryptWith_Passphrase&&(identical(other.field0, field0) || other.field0 == field0));
}


@override
int get hashCode {
    return Object.hash(runtimeType,field0);
}

@override
String toString() {
    return 'DecryptWith.passphrase(field0: $field0)';
}


}

/// @nodoc
abstract mixin class $DecryptWith_PassphraseCopyWith<$Res> implements $DecryptWithCopyWith<$Res> {
  factory $DecryptWith_PassphraseCopyWith(DecryptWith_Passphrase value, $Res Function(DecryptWith_Passphrase) _then) = _$DecryptWith_PassphraseCopyWithImpl;
@override @useResult
$Res call({
 String field0
});




}
/// @nodoc
class _$DecryptWith_PassphraseCopyWithImpl<$Res>
    implements $DecryptWith_PassphraseCopyWith<$Res> {
  _$DecryptWith_PassphraseCopyWithImpl(this._self, this._then);

  final DecryptWith_Passphrase _self;
  final $Res Function(DecryptWith_Passphrase) _then;

/// Create a copy of DecryptWith
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? field0 = null,}) {
  return _then(DecryptWith_Passphrase(
null == field0 ? _self.field0 : field0 // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class DecryptWith_Identity extends DecryptWith {
  const DecryptWith_Identity(this.field0): super._();
  

@override final  String field0;

/// Create a copy of DecryptWith
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$DecryptWith_IdentityCopyWith<DecryptWith_Identity> get copyWith => _$DecryptWith_IdentityCopyWithImpl<DecryptWith_Identity>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is DecryptWith_Identity&&(identical(other.field0, field0) || other.field0 == field0));
}


@override
int get hashCode {
    return Object.hash(runtimeType,field0);
}

@override
String toString() {
    return 'DecryptWith.identity(field0: $field0)';
}


}

/// @nodoc
abstract mixin class $DecryptWith_IdentityCopyWith<$Res> implements $DecryptWithCopyWith<$Res> {
  factory $DecryptWith_IdentityCopyWith(DecryptWith_Identity value, $Res Function(DecryptWith_Identity) _then) = _$DecryptWith_IdentityCopyWithImpl;
@override @useResult
$Res call({
 String field0
});




}
/// @nodoc
class _$DecryptWith_IdentityCopyWithImpl<$Res>
    implements $DecryptWith_IdentityCopyWith<$Res> {
  _$DecryptWith_IdentityCopyWithImpl(this._self, this._then);

  final DecryptWith_Identity _self;
  final $Res Function(DecryptWith_Identity) _then;

/// Create a copy of DecryptWith
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? field0 = null,}) {
  return _then(DecryptWith_Identity(
null == field0 ? _self.field0 : field0 // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc
mixin _$EncryptWith {

 String get field0;
/// Create a copy of EncryptWith
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$EncryptWithCopyWith<EncryptWith> get copyWith => _$EncryptWithCopyWithImpl<EncryptWith>(this as EncryptWith, _$identity);



@override
bool operator ==(Object other) {
  final _this = this as EncryptWith;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is EncryptWith&&(identical(other.field0, _this.field0) || other.field0 == _this.field0));
}


@override
int get hashCode {
  final _this = this as EncryptWith;
  return Object.hash(runtimeType,_this.field0);
}

@override
String toString() {
  final _this = this as EncryptWith;
  return 'EncryptWith(field0: ${_this.field0})';
}


}

/// @nodoc
abstract mixin class $EncryptWithCopyWith<$Res>  {
  factory $EncryptWithCopyWith(EncryptWith value, $Res Function(EncryptWith) _then) = _$EncryptWithCopyWithImpl;
@useResult
$Res call({
 String field0
});




}
/// @nodoc
class _$EncryptWithCopyWithImpl<$Res>
    implements $EncryptWithCopyWith<$Res> {
  _$EncryptWithCopyWithImpl(this._self, this._then);

  final EncryptWith _self;
  final $Res Function(EncryptWith) _then;

/// Create a copy of EncryptWith
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? field0 = null,}) {
  return _then(_self.copyWith(
field0: null == field0 ? _self.field0 : field0 // ignore: cast_nullable_to_non_nullable
as String,
  ));
}

}


/// Adds pattern-matching-related methods to [EncryptWith].
extension EncryptWithPatterns on EncryptWith {
/// A variant of `map` that fallback to returning `orElse`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( EncryptWith_Passphrase value)?  passphrase,TResult Function( EncryptWith_Recipients value)?  recipients,required TResult orElse(),}){
final _that = this;
switch (_that) {
case EncryptWith_Passphrase() when passphrase != null:
return passphrase(_that);case EncryptWith_Recipients() when recipients != null:
return recipients(_that);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// Callbacks receives the raw object, upcasted.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case final Subclass2 value:
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( EncryptWith_Passphrase value)  passphrase,required TResult Function( EncryptWith_Recipients value)  recipients,}){
final _that = this;
switch (_that) {
case EncryptWith_Passphrase():
return passphrase(_that);case EncryptWith_Recipients():
return recipients(_that);}
}
/// A variant of `map` that fallback to returning `null`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( EncryptWith_Passphrase value)?  passphrase,TResult? Function( EncryptWith_Recipients value)?  recipients,}){
final _that = this;
switch (_that) {
case EncryptWith_Passphrase() when passphrase != null:
return passphrase(_that);case EncryptWith_Recipients() when recipients != null:
return recipients(_that);case _:
  return null;

}
}
/// A variant of `when` that fallback to an `orElse` callback.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function( String field0)?  passphrase,TResult Function( String field0)?  recipients,required TResult orElse(),}) {final _that = this;
switch (_that) {
case EncryptWith_Passphrase() when passphrase != null:
return passphrase(_that.field0);case EncryptWith_Recipients() when recipients != null:
return recipients(_that.field0);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// As opposed to `map`, this offers destructuring.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case Subclass2(:final field2):
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function( String field0)  passphrase,required TResult Function( String field0)  recipients,}) {final _that = this;
switch (_that) {
case EncryptWith_Passphrase():
return passphrase(_that.field0);case EncryptWith_Recipients():
return recipients(_that.field0);}
}
/// A variant of `when` that fallback to returning `null`
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function( String field0)?  passphrase,TResult? Function( String field0)?  recipients,}) {final _that = this;
switch (_that) {
case EncryptWith_Passphrase() when passphrase != null:
return passphrase(_that.field0);case EncryptWith_Recipients() when recipients != null:
return recipients(_that.field0);case _:
  return null;

}
}

}

/// @nodoc


class EncryptWith_Passphrase extends EncryptWith {
  const EncryptWith_Passphrase(this.field0): super._();
  

@override final  String field0;

/// Create a copy of EncryptWith
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$EncryptWith_PassphraseCopyWith<EncryptWith_Passphrase> get copyWith => _$EncryptWith_PassphraseCopyWithImpl<EncryptWith_Passphrase>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is EncryptWith_Passphrase&&(identical(other.field0, field0) || other.field0 == field0));
}


@override
int get hashCode {
    return Object.hash(runtimeType,field0);
}

@override
String toString() {
    return 'EncryptWith.passphrase(field0: $field0)';
}


}

/// @nodoc
abstract mixin class $EncryptWith_PassphraseCopyWith<$Res> implements $EncryptWithCopyWith<$Res> {
  factory $EncryptWith_PassphraseCopyWith(EncryptWith_Passphrase value, $Res Function(EncryptWith_Passphrase) _then) = _$EncryptWith_PassphraseCopyWithImpl;
@override @useResult
$Res call({
 String field0
});




}
/// @nodoc
class _$EncryptWith_PassphraseCopyWithImpl<$Res>
    implements $EncryptWith_PassphraseCopyWith<$Res> {
  _$EncryptWith_PassphraseCopyWithImpl(this._self, this._then);

  final EncryptWith_Passphrase _self;
  final $Res Function(EncryptWith_Passphrase) _then;

/// Create a copy of EncryptWith
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? field0 = null,}) {
  return _then(EncryptWith_Passphrase(
null == field0 ? _self.field0 : field0 // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class EncryptWith_Recipients extends EncryptWith {
  const EncryptWith_Recipients(this.field0): super._();
  

@override final  String field0;

/// Create a copy of EncryptWith
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$EncryptWith_RecipientsCopyWith<EncryptWith_Recipients> get copyWith => _$EncryptWith_RecipientsCopyWithImpl<EncryptWith_Recipients>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is EncryptWith_Recipients&&(identical(other.field0, field0) || other.field0 == field0));
}


@override
int get hashCode {
    return Object.hash(runtimeType,field0);
}

@override
String toString() {
    return 'EncryptWith.recipients(field0: $field0)';
}


}

/// @nodoc
abstract mixin class $EncryptWith_RecipientsCopyWith<$Res> implements $EncryptWithCopyWith<$Res> {
  factory $EncryptWith_RecipientsCopyWith(EncryptWith_Recipients value, $Res Function(EncryptWith_Recipients) _then) = _$EncryptWith_RecipientsCopyWithImpl;
@override @useResult
$Res call({
 String field0
});




}
/// @nodoc
class _$EncryptWith_RecipientsCopyWithImpl<$Res>
    implements $EncryptWith_RecipientsCopyWith<$Res> {
  _$EncryptWith_RecipientsCopyWithImpl(this._self, this._then);

  final EncryptWith_Recipients _self;
  final $Res Function(EncryptWith_Recipients) _then;

/// Create a copy of EncryptWith
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? field0 = null,}) {
  return _then(EncryptWith_Recipients(
null == field0 ? _self.field0 : field0 // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

// dart format on
