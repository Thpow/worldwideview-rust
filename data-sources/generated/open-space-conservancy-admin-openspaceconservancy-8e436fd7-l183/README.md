# ADMIN.Open Space Conservancy

WorldWideView Rust data-source package for `arcgis.8e436fd75245.l183`.

ArcGIS FeatureServer layer 'ADMIN.OpenSpaceConservancy' from 'Open Space Conservancy'. Union and Snyder County polygon Layer. Includes all land deemed Open Space. Ex: State Parks, Ag Pres, SGL, Conservancy, Etc. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8e436fd752454231a28fbedf489dac1e
- Service: https://services1.arcgis.com/oX0kbxItOpLtURFa/arcgis/rest/services/Open_Space_Conservancy/FeatureServer
- Layer: `ADMIN.OpenSpaceConservancy` (`esriGeometryPolygon`)
- Owner: `lsmith_unioncounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
