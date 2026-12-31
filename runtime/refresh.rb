# `clone_from`, where that is more than a new clone in the place of the old value and somebody can tell: collections use it for what
# they have on both sides, some drop all that they have first, and a clone that panics leaves what was done before it.
module Rust
  # `how` says of what type `x` and `y` are: what kind of thing (see `Gen::refreshing`), what a clone of one copies, what goes
  # with one that is dropped, and then the same for what is in it, one or two; last, if there is a RefCell, where a clone of it finds
  # that in use ("" is wherever it is cloned).
  class << self
    # The block puts the new value where the old one is, if that is not done in place: before the old one is dropped, since that may panic.
    # `here`: where in std a RefCell says no that is `x` itself, if that is not the program's call.
    def refresh(x, y, how, here = nil, &put)
      kind, copied, dropped, inner, other = how
      return own_refresh(x, y, inner, other, &put) if kind == :own_box
      if x.is_a?(Cellular) && x.stands_in? && y.is_a?(x.class) # a Box that is an object of its own
        inner = kind == :new ? [:new, *[copied, dropped].map { |parts| parts.is_a?(::Array) ? parts[0] : parts }] : how unless kind == :held
        refresh_in(x, y.v, inner)
        return x
      end
      case kind
      when :inside then refresh(x, y, inner, "alloc/src/boxed.rs:2262:18", &put)
      when :own then own_refresh(x, y, inner, other, &put)
      when :one
        return x if x.equal?(y) && !x.respond_to?(:_0)
        unless x.instance_of?(y.class) && x.respond_to?(:_0)
          at = { Ok => inner, Err => other }[y.class]
          return refresh_whole(x, y, at ? [kind, copied, dropped, nil, nil, at[5]] : how, x.is_a?(Ok) ? "core/src/result.rs:1909:29" : "core/src/result.rs:1908:27", &put)
        end
        at = { Some => "core/src/option.rs:2288:42", Ok => "core/src/result.rs:1916:38", Err => "core/src/result.rs:1917:40" }[x.class] || "core/src/cmp.rs:745:16"
        x.class[refresh(x._0, y._0, x.is_a?(Err) ? other : inner, at) { |v| put&.(x.class[v]) }]
      when :cell
        blame(here) { cannot_clone } if y.state < 0
        refresh_in(x, y.v, inner, here)
        x
      when :cow
        return refresh_whole(x, y, how, here, &put) unless x.is_a?(Cow::Owned) && y.is_a?(Cow::Owned)
        Cow::Owned[refresh(x.v, y.v, inner) { |v| put&.(Cow::Owned[v]) }]
      when :heap
        refresh_list(x.a, y.a, inner)
        x
      when :list then refresh_list(x, y, inner)
      when :linked then refresh_list(x, y, inner, "alloc/src/collections/linked_list.rs:2303:18", true)
      when :array then refresh_list(x, y, inner, "core/src/array/mod.rs:464:14")
      when :boxed then x.size == y.size ? refresh_list(x, y, inner, "alloc/src/boxed.rs:2294:18") : refresh_whole(x, y, how, here, &put)
      when :afresh
        old = x.dup
        x.clear
        drop_parts(old, dropped)
        x.is_a?(::Hash) || x.is_a?(::Set) ? x.replace(anew(y, copied, how)) : y.each { |v| x << anew(v, copied == true || copied[0], how) }
        x
      else refresh_whole(x, y, how, here, &put)
      end
    end

    # A clone, in which a RefCell may turn out to be in use.
    def anew(y, copied, how, here = nil)
      place = how[5]
      return dup_parts(y, copied) unless place && place = place.empty? ? here : place
      blame(place) { dup_parts(y, copied) }
    end

    def refresh_in(cell, y, how, here = nil) = cell.v = refresh(cell.v, y, how, here) { |v| cell.v = v }

    # (A LinkedList lets go of what is too much from its end, one by one, and a panic there leaves it what is not gone yet.)
    def refresh_list(x, y, how, here = "alloc/src/slice.rs:838:16", linked = false)
      _, copied, dropped = how
      if x.size > y.size && !linked
        in_spite(x.slice!(y.size..)) { |v| drop_parts(v, dropped) }
      end
      had = [x.size, y.size].min
      had.times { |i| x[i] = refresh(x[i], y[i], how, here) { |v| x[i] = v } }
      drop_parts(x.pop, dropped) while x.size > y.size
      y[had..].each { |v| x << anew(v, copied, how, "core/src/ops/function.rs:166:5") }
      x
    end

    def refresh_slice(x, y, how)
      return x.clone_from_slice(y) if x.size != y.size # which panics
      x.size.times { |i| x[i] = refresh(x[i], y[i], how[3]) { |v| x[i] = v } }
      nil
    end

    # `list.fill(y)`, for which `y` itself ends up in the last place.
    def refresh_all(list, y, how)
      how = how[3]
      last = list.size - 1
      begin
        last.times { |i| list[i] = refresh(list[i], y, how) { |v| list[i] = v } }
      rescue StandardError
        drop_parts(y, how[2])
        raise
      end
      return drop_parts(y, how[2]) && nil if last < 0
      old = list[last]
      list[last] = y
      drop_parts(old, how[2])
      nil
    end

    def refresh_whole(x, y, how, here)
      _, copied, dropped = how
      made = anew(y, copied, how, here)
      if x.is_a?(Enum) || !x.instance_of?(made.class) || !x.respond_to?(:replace)
        yield made if block_given?
        drop_parts(x, dropped)
        return made
      end
      old = keep(x)
      x.replace(made)
      drop_parts(old, dropped)
      x
    end

    def own_refresh(x, y, name, by_place)
      return x.tap { x.public_send(name, y) } unless by_place
      cell = Cell.new(x)
      begin
        x.public_send(name, cell, y)
      ensure
        yield cell.v if block_given?
      end
      cell.v
    end
  end
end
