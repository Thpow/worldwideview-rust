# Flerd Pastures — Polygon layer

WorldWideView Rust data-source package for `arcgis.2689e62320be.l0`.

ArcGIS FeatureServer layer 'Polygon layer' from 'Flerd Pastures'. Layer for use by livestock team in Collector app to collect pasture information for mixed species groups.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2689e62320be4e71b8ba44a3481a969d
- Service: https://services5.arcgis.com/m2G1HX6mtf0Iwoos/arcgis/rest/services/Flerd_Pastures/FeatureServer
- Layer: `Polygon layer` (`esriGeometryPolygon`)
- Owner: `elijahg@stonebarnscenter.org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
