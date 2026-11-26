# Emergency Shelters — Emergency Shelter

WorldWideView Rust data-source package for `arcgis.e81df50da927.l0`.

ArcGIS FeatureServer layer 'Emergency Shelter' from 'Emergency Shelters'. A place for people to temporarily reside when they cannot live in their current residence or to protect occupants from severe weather.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e81df50da92749129d4cd54ff88f4743
- Service: https://gis.co.polk.mn.us/arcgis/rest/services/PublicSafety/EmergencyShelters_public/FeatureServer
- Layer: `Emergency Shelter` (`esriGeometryPoint`)
- Owner: `PolkGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
