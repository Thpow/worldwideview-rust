# ISU Campus (Picnic Tables and Blue Lights) — Point layer

WorldWideView Rust data-source package for `arcgis.ce5c4f0cfe07.l0`.

ArcGIS FeatureServer layer 'Point layer' from 'ISU Campus (Picnic Tables and Blue Lights)'. 3D map of the Illinois State University campus with the inclusion of the emergency call blue lights, and all of the picnic tables on campus with attribute data for each one

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ce5c4f0cfe07433ca57e68cabcd5b80d
- Service: https://services1.arcgis.com/utVR6GjejYAZciWt/arcgis/rest/services/ISU_Campus_(Picnic_Tables_and_Blue_Lights)/FeatureServer
- Layer: `Point layer` (`esriGeometryPoint`)
- Owner: `dtranks`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
