//! A labelled selection inside the original support. Never combine projected endpoints.

use super::{BasisStep, quantity, sample, string};
use fchem_elements::codec::{Decoder, Encoder};
use fchem_formulation::basis::weighed::{
    ArticlePoint, BalanceSelection, Co2LossCheck, JointSampleReceipt, RealizedComposition,
    WeighedArticle, WeighedFeed, WeighedFeedPoint, WeighedPuIndex,
};
use fchem_formulation::{FormulationCode, FormulationRefusal, FormulationResult, Rational};
use std::collections::BTreeMap;

pub(crate) struct Point<'a> {
    scale: Rational,
    offset_g: Rational,
    source: &'a str,
    readings: BTreeMap<String, Rational>,
    article_g: Option<Rational>,
}

pub(crate) enum Selection<'a> {
    Support,
    Single(Point<'a>, Option<&'a str>),
    ReplayPoint(Vec<u8>),
    Counted(&'a str, Vec<(Point<'a>, u32)>, Option<&'a str>),
    Replay(Vec<u8>),
}

pub(super) struct Selected<'a> {
    selection: &'a BalanceSelection,
    point: &'a WeighedFeedPoint,
    article: Option<(Rational, &'a ArticlePoint)>,
    partial_retention: bool,
}

impl<'a> Selection<'a> {
    pub(crate) fn parse(
        args: &'a [String],
        stdin: &mut impl std::io::Read,
    ) -> FormulationResult<Self> {
        let (save, args) = match args {
            [] => return Ok(Self::Support),
            [flag, path] if flag == "--replay-sample" => {
                return sample::read(path, stdin).map(Self::Replay);
            }
            [flag, path] if flag == "--replay-point" => {
                return sample::read(path, stdin).map(Self::ReplayPoint);
            }
            [flag, path, rest @ ..] if flag == "--save-point" => {
                let point = Point::parse(rest)?.ok_or_else(|| invalid("missing balance point"))?;
                return Ok(Self::Single(point, Some(path)));
            }
            [flag, path, rest @ ..] if flag == "--save-sample" => {
                if rest.first().map(String::as_str) != Some("--empirical") {
                    return Err(invalid("--save-sample requires a counted sample"));
                }
                (Some(path.as_str()), rest)
            }
            _ => (None, args),
        };
        let [flag, source, rest @ ..] = args else {
            return Err(invalid("incomplete balance point or sample"));
        };
        if flag != "--empirical" {
            let point = Point::parse(args)?.ok_or_else(|| invalid("missing balance point"))?;
            return Ok(Self::Single(point, None));
        }
        if rest.first().map(String::as_str) != Some("--count")
            || source.trim().is_empty()
            || source.trim() != source
        {
            return Err(invalid(
                "expected --empirical SOURCE followed by --count N and a balance point",
            ));
        }
        let mut rows = Vec::new();
        for block in rest[1..].split(|s| s == "--count") {
            let [count, args @ ..] = block else {
                return Err(invalid("missing occurrence count"));
            };
            if rows.len() == 64 {
                return Err(invalid("at most 64 distinct observations per sample"));
            }
            let times = count
                .parse::<u32>()
                .map_err(|_| invalid("invalid occurrence count"))?;
            let point =
                Point::parse(args)?.ok_or_else(|| invalid("missing counted balance point"))?;
            rows.push((point, times));
        }
        Ok(Self::Counted(source, rows, save))
    }

    pub(super) fn render(
        self,
        feed: &WeighedFeed,
        article: Option<&WeighedArticle<'_>>,
        origin: &str,
        recipe_digest: &str,
        digest: &str,
        render: impl Fn(Option<Selected<'_>>) -> FormulationResult<String>,
    ) -> FormulationResult<String> {
        let partial_retention = article.is_some_and(|a| !a.partial_retention().is_empty());
        let single = |state: &RealizedComposition<'_>, indicated: Option<Rational>| {
            if state.law().is_some() {
                return Err(invalid("a single point cannot contain an empirical sample"));
            }
            let (selection, point) = state
                .nominal()
                .ok_or_else(|| invalid("missing selected balance point"))?;
            let finished = match (article, indicated) {
                (None, None) => None,
                (Some(article), Some(g)) => Some(article.evaluate(
                    &selection.readings_g,
                    g,
                    selection.scale,
                    selection.offset_g,
                )?),
                (Some(_), None) => return Err(invalid("missing final article reading")),
                (None, Some(_)) => return Err(invalid("no article in the weighing record")),
            };
            render(Some(Selected {
                selection,
                point,
                article: indicated.zip(finished.as_ref()),
                partial_retention,
            }))
        };
        let (composition, save, readings, final_bytes) = match &self {
            Self::Support => return render(None),
            Self::Single(row, save) => {
                let composition = feed.joint_support().realize(Some(row.selection()), None)?;
                let output = single(&composition, row.article_g)?;
                if let Some(path) = save {
                    // Preserve the raw indication only. Recompute masses,
                    // retention, projections and any requested checks on read.
                    let mut checkpoint = Encoder::new();
                    if let Some(g) = row.article_g {
                        checkpoint.field(&g);
                    }
                    let bytes = sample::encode(
                        sample::Kind::Point,
                        recipe_digest,
                        digest,
                        &composition.to_replay_bytes(),
                        &checkpoint.finish(),
                    );
                    sample::save(path, &bytes)?;
                }
                return Ok(output);
            }
            Self::ReplayPoint(bytes) => {
                let (batch, checkpoint) =
                    sample::decode(sample::Kind::Point, bytes, recipe_digest, digest)?;
                let state = feed.joint_support().replay(batch)?;
                let mut input = Decoder::new(checkpoint);
                let indicated = article.map(|_| input.field()).transpose()?;
                input.finish()?;
                return single(&state, indicated);
            }
            Self::Counted(source, rows, save) => {
                let receipt = JointSampleReceipt {
                    weighing: feed.record().clone(),
                    source: (*source).to_owned(),
                    observations: rows.iter().map(|(p, n)| (p.selection(), *n)).collect(),
                };
                let readings = rows
                    .iter()
                    .filter_map(|(row, _)| row.article_g.map(|g| (row.source.to_owned(), g)))
                    .collect::<BTreeMap<_, _>>();
                (
                    feed.joint_support().realize(None, Some(receipt))?,
                    *save,
                    readings,
                    None,
                )
            }
            Self::Replay(bytes) => {
                let (batch, final_bytes) =
                    sample::decode(sample::Kind::Counted, bytes, recipe_digest, digest)?;
                let state = feed.joint_support().replay(batch)?;
                if state.nominal().is_some() || article.is_some() == final_bytes.is_empty() {
                    return Err(invalid("sample does not match the requested checkpoints"));
                }
                (state, None, BTreeMap::new(), Some(final_bytes))
            }
        };
        let law = composition
            .law()
            .ok_or_else(|| invalid("missing joint sample"))?;
        let counts = law
            .observations()
            .map(|(row, _, count)| format!("{}:{count}", string(&row.source)))
            .collect::<Vec<_>>()
            .join(",");
        let mut reports = Vec::new();
        let mut checkpoint = Vec::new();
        if let Some(article) = article {
            let finished = match final_bytes {
                Some(bytes) => law.replay_article(article, bytes)?,
                None => law.finish_article(article, &readings)?,
            };
            if save.is_some() {
                checkpoint = finished.to_replay_bytes();
            }
            for row in finished.observations() {
                reports.push(render(Some(Selected {
                    selection: row.selection,
                    point: row.feed,
                    article: Some((row.indicated_g, &row.article)),
                    partial_retention,
                }))?);
            }
        } else {
            if !readings.is_empty() {
                return Err(invalid("no article in the weighing record"));
            }
            for (selection, point, _) in law.observations() {
                reports.push(render(Some(Selected {
                    selection,
                    point,
                    article: None,
                    partial_retention,
                }))?);
            }
        }
        if let Some(path) = save {
            let bytes = sample::encode(
                sample::Kind::Counted,
                recipe_digest,
                digest,
                &composition.to_replay_bytes(),
                &checkpoint,
            );
            sample::save(path, &bytes)?;
        }
        let reports = reports.join(",");
        Ok(format!(
            r#"{{"source":{},"counts":{{{counts}}},"sample":{{"source":{},"origin":{},"weighing_record_blake3":{},"reports":[{reports}]}}}}"#,
            string(law.source()),
            string(law.source()),
            string(origin),
            string(digest)
        ))
    }
}

fn invalid(reason: impl Into<String>) -> FormulationRefusal {
    FormulationRefusal::new(
        FormulationCode::CompositionEnclosure,
        reason,
        "Use --balance-point SCALE OFFSET_G SOURCE, one --feed-reading SLOT INDICATED_G per slot \
         and --article-reading INDICATED_G exactly when the record has an article. For a sample, \
         start with --empirical SOURCE and prefix each distinctly labelled point with --count N \
         using an integer from 1 to 4294967295.",
    )
}

impl<'a> Point<'a> {
    fn selection(&self) -> BalanceSelection {
        BalanceSelection {
            source: self.source.to_owned(),
            scale: self.scale,
            offset_g: self.offset_g,
            readings_g: self.readings.clone(),
        }
    }

    pub(crate) fn parse(args: &'a [String]) -> FormulationResult<Option<Self>> {
        if args.is_empty() {
            return Ok(None);
        }
        let [flag, scale, offset, source, rest @ ..] = args else {
            return Err(invalid("incomplete balance point"));
        };
        if flag != "--balance-point"
            || source.trim().is_empty()
            || source.chars().any(char::is_control)
        {
            return Err(invalid(
                "expected a balance point with a nonempty selection source",
            ));
        }
        let mut rest = rest;
        let mut readings = BTreeMap::new();
        let mut article_g = None;
        while !rest.is_empty() {
            rest = match rest {
                [flag, slot, value, tail @ ..] if flag == "--feed-reading" => {
                    if readings.insert(slot.clone(), value.parse()?).is_some() {
                        return Err(invalid(format!("duplicate reading for {slot:?}")));
                    }
                    tail
                }
                [flag, value, tail @ ..] if flag == "--article-reading" && article_g.is_none() => {
                    article_g = Some(value.parse()?);
                    tail
                }
                _ => {
                    return Err(invalid(format!(
                        "unexpected or incomplete option {:?}",
                        rest[0]
                    )));
                }
            };
        }
        if readings.is_empty() {
            return Err(invalid("missing feed readings"));
        }
        Ok(Some(Self {
            scale: scale.parse()?,
            offset_g: offset.parse()?,
            source,
            readings,
            article_g,
        }))
    }
}

impl Selected<'_> {
    pub(super) fn render(
        self,
        groups: &[&BasisStep],
        pu: Option<&WeighedPuIndex<'_>>,
        co2: Option<&Co2LossCheck<'_>>,
    ) -> FormulationResult<String> {
        let (selection, point) = (self.selection, self.point);
        let mut shares = Vec::new();
        for group in groups {
            let mass = group.members.iter().try_fold(Rational::ZERO, |sum, name| {
                sum.checked_add(point.mass_g[name])
            })?;
            shares.push(format!(
                r#"{{"group":{},"corrected_g":"{}","feed_fraction":"{}"}}"#,
                string(&group.basis),
                mass,
                mass.checked_div(point.total_g)?
            ));
        }
        let slots = point
            .mass_g
            .iter()
            .map(|(slot, mass)| {
                format!(
                    r#"{{"slot":{},"indicated_g":"{}","corrected_g":"{}","fraction":"{}"}}"#,
                    string(slot),
                    selection.readings_g[slot],
                    mass,
                    point.fractions[slot],
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        let finished = match self.article {
            None => String::new(),
            Some((reading, p)) => {
                let retained = p
                    .retained_fractions
                    .iter()
                    .map(|(slot, fraction)| {
                        if self.partial_retention {
                            return format!(
                                r#"{{"slot":{},"fraction":"{}","retained_mass_g":"{}","outgoing_mass_g":"{}"}}"#,
                                string(slot), fraction, p.retained_mass_g[slot], p.outgoing_mass_g[slot],
                            );
                        }
                        format!(r#"{{"slot":{},"fraction":"{}"}}"#, string(slot), fraction)
                    })
                    .collect::<Vec<_>>()
                    .join(",");
                let loss = if self.partial_retention {
                    format!(r#","net_loss_g":"{}""#, p.net_loss_g)
                } else {
                    String::new()
                };
                format!(
                    concat!(
                        r#","article":{{"indicated_g":"{}","corrected_g":"{}","unassigned_net_loss_g":"{}","#,
                        r#""retained":[{}],"remainder_fraction":"{}"{}}}"#
                    ),
                    reading,
                    p.article_mass_g,
                    p.unassigned_loss_g,
                    retained,
                    p.remainder_fraction,
                    loss,
                )
            }
        };
        let gas = match co2 {
            Some(check) => {
                let (reading, _) = self
                    .article
                    .ok_or_else(super::command::missing_co2_inputs)?;
                let row = check.balance_at(
                    &selection.readings_g,
                    reading,
                    selection.scale,
                    selection.offset_g,
                )?;
                format!(r#","co2_check":{}"#, super::command::selected_co2(row))
            }
            None => String::new(),
        };
        let index = match pu {
            Some(pu) => {
                let bounds =
                    pu.index_at(&selection.readings_g, selection.scale, selection.offset_g)?;
                format!(r#","pu_index":{}"#, quantity(bounds, "index"))
            }
            None => String::new(),
        };
        Ok(format!(
            concat!(
                r#","balance_point":{{"source":{},"conditional":true,"admitted":false,"#,
                r#""scale":"{}","offset_g":"{}","corrected_total_g":"{}","groups":[{}],"slots":[{}]{}{}{}}}"#
            ),
            string(&selection.source),
            selection.scale,
            selection.offset_g,
            point.total_g,
            shares.join(","),
            slots,
            index,
            finished,
            gas,
        ))
    }
}
