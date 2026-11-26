# Nearby Wind Farms

WorldWideView Rust data-source package for `arcgis.b8b105d7390b.l0`.

ArcGIS FeatureServer layer 'Nearby Wind Farms' from 'Wind Farms'. Wind farms near the proposed Swift Wind Farm.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b8b105d7390b49f19c0bda6ac2086120
- Service: https://services2.arcgis.com/j80Jz20at6Bi0thr/arcgis/rest/services/Wind_Farms_/FeatureServer
- Layer: `Nearby Wind Farms` (`esriGeometryPoint`)
- Owner: `Learn_ArcGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
