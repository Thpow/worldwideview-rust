# FWS R7 Realty GeoPDF Map Indexes — GenLS 30K - Alaska Maritime NWR

WorldWideView Rust data-source package for `arcgis.816779292630.l18`.

ArcGIS FeatureServer layer 'GenLS 30K - Alaska Maritime NWR' from 'FWS_R7_Realty_GeoPDF_Map_Indexes_Feature_Layer'. This feature service shows the index grid that is used as the basis for an automated map series covering the National Wildlife Refuges in Alaska. The grid is comprised of a series of tiles, each 25 miles east/west by 25 miles north/south.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=816779292630430d91d0c20eb1efd1f2
- Service: https://services.arcgis.com/QVENGdaPbd4LUkLV/arcgis/rest/services/FWS_R7_Realty_GeoPDF_Map_Indexes_Feature_Layer/FeatureServer
- Layer: `GenLS 30K - Alaska Maritime NWR` (`esriGeometryPolygon`)
- Owner: `scott_mcgee@fws.gov_fws`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
