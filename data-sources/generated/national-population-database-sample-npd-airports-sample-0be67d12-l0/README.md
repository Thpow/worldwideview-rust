# National Population Database Sample — NPD Airports Sample

WorldWideView Rust data-source package for `arcgis.0be67d125ae3.l0`.

ArcGIS FeatureServer layer 'NPD_Airports_Sample' from 'National Population Database Sample'. This is a sample of the Health and Safety Executive's National Population Database (NPD) containing 25 different individual layers of population data. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0be67d125ae3435cbd3e2e2bb245f942
- Service: https://services-eu1.arcgis.com/WArKRTa00nSZbjj1/arcgis/rest/services/National_Population_Database_Sample/FeatureServer
- Layer: `NPD_Airports_Sample` (`esriGeometryPoint`)
- Owner: `npd_hse`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
