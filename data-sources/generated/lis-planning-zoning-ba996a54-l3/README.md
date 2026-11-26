# LIS Planning — Zoning

WorldWideView Rust data-source package for `arcgis.ba996a548cdb.l3`.

ArcGIS FeatureServer layer 'Zoning' from 'LIS_Planning'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ba996a548cdb4f9bbc1f149e02511c41
- Service: https://services6.arcgis.com/PArfeTGcwA9RGNzN/arcgis/rest/services/LIS_Planning/FeatureServer
- Layer: `Zoning` (`esriGeometryPolygon`)
- Owner: `PCGISAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
