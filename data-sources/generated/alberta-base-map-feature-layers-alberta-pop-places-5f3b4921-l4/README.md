# Alberta Base Map Feature Layers — Alberta Pop Places

WorldWideView Rust data-source package for `arcgis.5f3b4921289a.l4`.

ArcGIS FeatureServer layer 'Alberta_Pop_Places' from 'Alberta Base Map Feature Layers'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5f3b4921289a45f3882f7e8237d935f7
- Service: https://services2.arcgis.com/jQV6VMr2Loovu7GU/arcgis/rest/services/AB_Base_Maps_FGDB/FeatureServer
- Layer: `Alberta_Pop_Places` (`esriGeometryPoint`)
- Owner: `alberta-geological-survey`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
