# Prohibited Areas

WorldWideView Rust data-source package for `arcgis.354ee0c77484.l0`.

ArcGIS FeatureServer layer 'Prohibited_Areas' from 'Prohibited_Areas'. Prohibited airspace areas depicted on the United States, Puerto Rico, and Virgin Islands’ aeronautical charts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=354ee0c77484461198ebf728a2fca50c
- Service: https://services6.arcgis.com/ssFJjBXIUyZDrSYZ/arcgis/rest/services/Prohibited_Areas/FeatureServer
- Layer: `Prohibited_Areas` (`esriGeometryPolygon`)
- Owner: `AeronauticalInformationServices_FAA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
