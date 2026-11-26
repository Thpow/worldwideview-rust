# Historic Fire Perimeters

WorldWideView Rust data-source package for `arcgis.dff72bc4ed20.l0`.

ArcGIS FeatureServer layer 'HistoricFirePerimeters' from 'Historic Fire Perimeters'. Historic fire perimeters from 1910 to 2020.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dff72bc4ed2043adab6be519cb35798a
- Service: https://services3.arcgis.com/JmPiYilyU1x5zuxM/arcgis/rest/services/HistoricFirePerimeters_Public/FeatureServer
- Layer: `HistoricFirePerimeters` (`esriGeometryPolygon`)
- Owner: `SiskiyouGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
