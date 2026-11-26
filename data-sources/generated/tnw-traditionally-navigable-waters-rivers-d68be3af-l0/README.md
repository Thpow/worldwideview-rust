# TNW — Traditionally Navigable Waters - Rivers

WorldWideView Rust data-source package for `arcgis.d68be3afac18.l0`.

ArcGIS FeatureServer layer 'Traditionally Navigable Waters - Rivers' from 'TNW'. This dataset consists of the traditionally navigable waters in Arizona.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d68be3afac184babb541b410a80abcad
- Service: https://services.arcgis.com/SzoH1oFM2apCSkx3/arcgis/rest/services/TNW/FeatureServer
- Layer: `Traditionally Navigable Waters - Rivers` (`esriGeometryPolyline`)
- Owner: `adeq_gisnp`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
