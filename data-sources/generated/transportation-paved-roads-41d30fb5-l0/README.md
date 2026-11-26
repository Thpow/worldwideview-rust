# Transportation — Paved Roads

WorldWideView Rust data-source package for `arcgis.41d30fb545ea.l0`.

ArcGIS FeatureServer layer 'Paved Roads' from 'Transportation'. published by GPI on 12/12/2019 with data from People's GIS

- ArcGIS item: https://www.arcgis.com/home/item.html?id=41d30fb545ea479bab7f883eb67f8edb
- Service: https://services9.arcgis.com/lKZdAVbtfKOm7YR7/arcgis/rest/services/Transportation/FeatureServer
- Layer: `Paved Roads` (`esriGeometryPolyline`)
- Owner: `rnalewajk_temp`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
