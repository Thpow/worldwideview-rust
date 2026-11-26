# Watershed Classroom Map — Monitoring Locations

WorldWideView Rust data-source package for `arcgis.db781ceb521e.l0`.

ArcGIS FeatureServer layer 'Monitoring Locations' from 'Watershed Classroom Map Feature Layer'. The Petaluma Watershed Atlas is an interactive map for the community to explore watershed-focused features of interest.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=db781ceb521e4eacbc6020dddb3f9df7
- Service: https://services9.arcgis.com/S87ZWifpvPdYZ4nJ/arcgis/rest/services/Watershed_Classroom_Interactive_Map/FeatureServer
- Layer: `Monitoring Locations` (`esriGeometryPoint`)
- Owner: `jbryant_wya`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
