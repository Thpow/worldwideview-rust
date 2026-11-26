# Axis GIS Data Sync — Address Points

WorldWideView Rust data-source package for `arcgis.ab10b8b29b75.l86`.

ArcGIS FeatureServer layer 'Address_Points' from 'AxisGISDataSync'. AxisGIS Derived Tax Map Data

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ab10b8b29b7546c18c31328dc0afa19c
- Service: https://services2.arcgis.com/zDoaAaxknjHlpdti/arcgis/rest/services/AxisGISDataSync/FeatureServer
- Layer: `Address_Points` (`esriGeometryPoint`)
- Owner: `skgisadmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
