# Rinearson Web — Project Boundary

WorldWideView Rust data-source package for `arcgis.f12c8ae643a3.l0`.

ArcGIS FeatureServer layer 'ProjectBoundary' from 'Rinearson Web Feature Layer_WFL1'. This dataset references rough habitat boundaries at Rinearson Natural Area restoration site. This dataset was developed to accompany and support a Storymap product describing the ecological restoration in Portland Harbor. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f12c8ae643a348ca9ccdb5f1addb2c6d
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Rinearson_Web_Feature_Layer_WFL1/FeatureServer
- Layer: `ProjectBoundary` (`esriGeometryPolyline`)
- Owner: `jodie.robinson_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
