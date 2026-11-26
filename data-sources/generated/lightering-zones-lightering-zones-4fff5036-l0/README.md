# Lightering Zones

WorldWideView Rust data-source package for `arcgis.4fff5036bdfc.l0`.

ArcGIS FeatureServer layer 'Lightering Zones' from 'Lightering Zones'. Lightering is the process of transferring oil between vessels or to an offshore offloading and temporary storage facility; lightering zones are the areas where these transfers are designated (allowed or prohibited). 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4fff5036bdfc43b8abba239c064190d0
- Service: https://coast.noaa.gov/arcgis/rest/services/Hosted/LighteringZones/FeatureServer
- Layer: `Lightering Zones` (`esriGeometryPolygon`)
- Owner: `marinecadastre_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
