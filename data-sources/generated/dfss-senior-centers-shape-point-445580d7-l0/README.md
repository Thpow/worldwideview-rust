# DFSS Senior Centers — shape point

WorldWideView Rust data-source package for `arcgis.445580d73ded.l0`.

ArcGIS FeatureServer layer 'shape_point' from 'DFSS Senior Centers'. Department of Family and Support Services - Regional and Satellite Senior Centers: https://www.chicago.gov/city/en/depts/fss/provdrs/senior/svcs/regional_senior_centers.html

- ArcGIS item: https://www.arcgis.com/home/item.html?id=445580d73ded4a3d8dad4e6f8ced49a9
- Service: https://services7.arcgis.com/A03QrhyHnDaUmK0W/arcgis/rest/services/DFSS_Senior_Centers/FeatureServer
- Layer: `shape_point` (`esriGeometryMultipoint`)
- Owner: `CDPH.GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
