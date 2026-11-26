# Power Plants (marinecadastre noaa)

WorldWideView Rust data-source package for `arcgis.f94681f0a076.l0`.

ArcGIS FeatureServer layer 'Power Plants' from 'Power Plants'. This data set depicts the locations of facilities that generate electricity.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f94681f0a07641a2a628786662083982
- Service: https://coast.noaa.gov/arcgis/rest/services/Hosted/PowerPlants/FeatureServer
- Layer: `Power Plants` (`esriGeometryPoint`)
- Owner: `marinecadastre_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
