# `clone_from`, where that is more than a new clone in the place of the old value and somebody can tell: collections use it for what
# they have on both sides, some drop all that they have first, and a clone that panics leaves what was done before it.
module Rust
  # `how` says of what type `x` and `y` are: what kind of thing (see `Gen::refreshing`), what a clone of one copies, what goes
  # with one that is dropped, and then the same for what is in it.
  class << self
    # The block puts the new value where the old one is, if that is not done in place: before the old one is dropped, since that may panic.
    def refresh(x, y, how, &put)
      kind, copied, dropped, inner, other = how
      return own_refresh(x, y, inner, other, &put) if kind == :own_box
      if x.is_a?(Cellular) && x.stands_in? && y.is_a?(x.class) # a Box that is an object of its own
        inner = kind == :new ? [:new, *[copied, dropped].map { |parts| parts.is_a?(::Array) ? parts[0] : parts }] : how unless kind == :held
        refresh_in(x, y.v, inner)
        return x
      end
      case kind
      when :own then own_refresh(x, y, inner, other, &put)
      when :one
        return x if x.equal?(y) && !x.respond_to?(:_0)
        return refresh_whole(x, y, copied, dropped, &put) unless x.instance_of?(y.class) && x.respond_to?(:_0)
        x.class[refresh(x._0, y._0, x.is_a?(Err) ? other : inner) { |v| put&.(x.class[v]) }]
      when :cell
        panic_in("core/src/cell.rs:1463:44", +"RefCell already mutably borrowed") if y.state < 0
        refresh_in(x, y.v, inner)
        x
      when :cow
        return refresh_whole(x, y, copied, dropped, &put) unless x.is_a?(Cow::Owned) && y.is_a?(Cow::Owned)
        Cow::Owned[refresh(x.v, y.v, inner) { |v| put&.(Cow::Owned[v]) }]
      when :heap
        refresh_list(x.a, y.a, inner)
        x
      when :list, :linked then refresh_list(x, y, inner, kind == :linked)
      when :boxed then x.size == y.size ? refresh_list(x, y, inner) : refresh_whole(x, y, copied, dropped, &put)
      when :afresh
        old = x.dup
        x.clear
        drop_parts(old, dropped)
        x.is_a?(::Hash) || x.is_a?(::Set) ? x.replace(dup_parts(y, copied)) : y.each { |v| x << dup_parts(v, copied == true || copied[0]) }
        x
      else refresh_whole(x, y, copied, dropped, &put)
      end
    end

    def refresh_in(cell, y, how) = cell.v = refresh(cell.v, y, how) { |v| cell.v = v }

    # (A LinkedList lets go of what is too much from its end, one by one, and a panic there leaves it what is not gone yet.)
    def refresh_list(x, y, how, linked = false)
      _, copied, dropped = how
      if x.size > y.size && !linked
        in_spite(x.slice!(y.size..)) { |v| drop_parts(v, dropped) }
      end
      had = [x.size, y.size].min
      had.times { |i| x[i] = refresh(x[i], y[i], how) { |v| x[i] = v } }
      drop_parts(x.pop, dropped) while x.size > y.size
      y[had..].each { |v| x << dup_parts(v, copied) }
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

    def refresh_whole(x, y, copied, dropped)
      made = dup_parts(y, copied)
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
