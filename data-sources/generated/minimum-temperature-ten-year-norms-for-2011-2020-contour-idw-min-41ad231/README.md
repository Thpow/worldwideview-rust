# Contour Idw Min

WorldWideView Rust data-source package for `arcgis.41ad2317405b.l0`.

ArcGIS FeatureServer layer 'Contour_Idw_Min' from 'Minimum Temperature Ten Year Norms for 2011-2020'. Minimum Temperature Ten Year Norms for 2011-2020 from 24 weather stations in Ontario. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=41ad2317405b44a7ac1c985e85d50f54
- Service: https://services1.arcgis.com/pbmLC0kii9WWwA29/arcgis/rest/services/Annual_Average_Minimum_Temperature/FeatureServer
- Layer: `Contour_Idw_Min` (`esriGeometryPolygon`)
- Owner: `OMAFRAGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
