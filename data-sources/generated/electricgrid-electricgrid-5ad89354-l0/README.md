# Electric Grid (admincoh)

WorldWideView Rust data-source package for `arcgis.5ad8935415f7.l0`.

ArcGIS FeatureServer layer 'ElectricGrid' from 'ElectricGrid'. Electric grid used for pole tags and other asset tagging

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5ad8935415f74c3089964f1b3f595446
- Service: https://services1.arcgis.com/1pXnFsHirWAc6772/arcgis/rest/services/ElectricGrid/FeatureServer
- Layer: `ElectricGrid` (`esriGeometryPolygon`)
- Owner: `admincoh`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
