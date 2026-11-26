# SF19 EX MMI Overview — Epicenter Shaken Fury2019

WorldWideView Rust data-source package for `arcgis.2c4535f1df37.l0`.

ArcGIS FeatureServer layer 'Epicenter_ShakenFury2019' from 'SF19_EX_MMI_Overview'. Shows exercise MMI from 7.7 earthquake rupture along the southwest segement of the Cottonwood Grove Fault of the NMSZ.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2c4535f1df374a7192ff347897991f2d
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/SF19_EX_MMI_Overview/FeatureServer
- Layer: `Epicenter_ShakenFury2019` (`esriGeometryPoint`)
- Owner: `FEMA_MAC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
