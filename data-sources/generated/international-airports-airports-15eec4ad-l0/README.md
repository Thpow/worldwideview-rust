# International Airports: Airports

WorldWideView Rust data-source package for `arcgis.15eec4adc266.l0`.

ArcGIS FeatureServer layer 'Airports' from 'International Airports'. Airports of the United States, Puerto Rico, and Virgin Islands.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=15eec4adc26642d896a524190762152a
- Service: https://services6.arcgis.com/ssFJjBXIUyZDrSYZ/arcgis/rest/services/US_Airport/FeatureServer
- Layer: `Airports` (`esriGeometryPoint`)
- Owner: `layermanager`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
