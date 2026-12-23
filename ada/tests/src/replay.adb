package body Replay is

   function Compare
     (Got : Real; Want : String; Tolerance : Long_Float := 0.0)
      return Outcome
   is
      Parsed : constant Helpers.Parsed := Helpers.Parse (Want);
   begin
      if not Parsed.Valid then
         return (Same => False, Relative => 0.0);
      end if;
      declare
         Wanted : constant Real := Parsed.Value;
      begin
         if Wanted /= Wanted or else Got /= Got then
            return
              (Same     => Wanted /= Wanted and then Got /= Got,
               Relative => 0.0);
         elsif Got = Wanted then
            return
              (Same     =>
                 Helpers.Is_Negative (Got) = Helpers.Is_Negative (Wanted),
               Relative => 0.0);
         elsif not Helpers.Is_Finite (Got)
           or else not Helpers.Is_Finite (Wanted)
         then
            return (Same => False, Relative => 0.0);
         end if;
         declare
            Diff  : constant Long_Float :=
              abs (Long_Float (Got) - Long_Float (Wanted));
            Scale : constant Long_Float := abs (Long_Float (Wanted));
            Rel   : constant Long_Float :=
              (if Scale = 0.0 then Diff else Diff / Scale);
         begin
            return (Same => Rel <= Tolerance, Relative => Rel);
         end;
      end;
   end Compare;

end Replay;
