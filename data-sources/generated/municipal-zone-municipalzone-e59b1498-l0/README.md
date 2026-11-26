# Municipal Zone

WorldWideView Rust data-source package for `arcgis.e59b1498eaab.l0`.

ArcGIS FeatureServer layer 'MunicipalZone' from 'Municipal Zone'. A polygon feature class of Miami-Dade County Municipal Zoning Districts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e59b1498eaab436f927dc54198d56b5b
- Service: https://services.arcgis.com/8Pc9XBTAsYuxx9Ny/arcgis/rest/services/MunicipalZone_gdb/FeatureServer
- Layer: `MunicipalZone` (`esriGeometryPolygon`)
- Owner: `MDPublisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
