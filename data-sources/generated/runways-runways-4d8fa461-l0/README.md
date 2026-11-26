# Runways (Aeronautical Information Services FAA)

WorldWideView Rust data-source package for `arcgis.4d8fa46181aa.l0`.

ArcGIS FeatureServer layer 'Runways' from 'Runways'. Runways seen on the United States, Puerto Rico, and Virgin Islands' aeronautical charts

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4d8fa46181aa470d809776c57a8ab1f6
- Service: https://services6.arcgis.com/ssFJjBXIUyZDrSYZ/arcgis/rest/services/Runways/FeatureServer
- Layer: `Runways` (`esriGeometryPolygon`)
- Owner: `AeronauticalInformationServices_FAA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
