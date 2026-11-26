# mmr prec days50mm

WorldWideView Rust data-source package for `arcgis.acc323ea12ab.l0`.

ArcGIS FeatureServer layer 'mmr_prec_days50mm' from 'mmr_prec_days50mm'. Precipitation (# days more than 50mm) as proxy for flash floods, aggregated to admin 3

- ArcGIS item: https://www.arcgis.com/home/item.html?id=acc323ea12ab4230bb707fce74a9fd17
- Service: https://services1.arcgis.com/BPIeinSzAFAG8cOU/arcgis/rest/services/mmr_prec_days50mm/FeatureServer
- Layer: `mmr_prec_days50mm` (`esriGeometryPolygon`)
- Owner: `510global`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
