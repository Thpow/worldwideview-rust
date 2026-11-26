# Crime Incidents (opendataCLE)

WorldWideView Rust data-source package for `arcgis.e15e8989c83e.l0`.

ArcGIS FeatureServer layer 'Crime_Incidents' from 'Crime Incidents'. Crime incident locations posted by City of Cleveland Public Safety, Division of Police.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e15e8989c83e4cbd841fb171a6c62f68
- Service: https://services3.arcgis.com/dty2kHktVXHrqO8i/arcgis/rest/services/Crime_Incidents_P1RMS/FeatureServer
- Layer: `Crime_Incidents` (`esriGeometryPoint`)
- Owner: `opendataCLE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
