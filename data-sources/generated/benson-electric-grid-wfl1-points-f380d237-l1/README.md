# Benson Electric Grid — Points

WorldWideView Rust data-source package for `arcgis.f380d2375852.l1`.

ArcGIS FeatureServer layer 'Points' from 'Benson Electric Grid_WFL1'. Mapped in 2016-2017. Contains Primary/Secondary Poles and transformers.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f380d23758524025aa9cc0bcab4d42a0
- Service: https://services3.arcgis.com/NLzwjyBfSbZkEQfm/arcgis/rest/services/Benson_Electric_Grid_WFL1/FeatureServer
- Layer: `Points` (`esriGeometryPoint`)
- Owner: `Flinn_Electricities`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
