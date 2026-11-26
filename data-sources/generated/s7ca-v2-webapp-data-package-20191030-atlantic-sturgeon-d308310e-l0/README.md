# Atlantic Sturgeon

WorldWideView Rust data-source package for `arcgis.d308310e7559.l0`.

ArcGIS FeatureServer layer 'Atlantic Sturgeon' from 'S7CA_v2_WebApp_Data_Package_20191030'. These Section 7 Consultation Area data are intended to aid Federal action agencies during their S7 responsibilities under the Endangered Species Act (ESA) and with their determination whether activities authorized, funded, or carried out by a Federal agency may affect species listed by NOAA Fisheries under the ESA. This does not replace the Section

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d308310e755942b589356e4b5978acc5
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/S7CA_v2_WebApp_Data_Package_20191030/FeatureServer
- Layer: `Atlantic Sturgeon` (`esriGeometryPolygon`)
- Owner: `talya.tenbrink_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
