# 2025May19 finaltracks — nws dat damage pnts

WorldWideView Rust data-source package for `arcgis.7f89998bca60.l0`.

ArcGIS FeatureServer layer 'nws_dat_damage_pnts' from '2025May19_finaltracks'. NWS Tulsa tornado damage survey information for the May 19, 2025 event.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7f89998bca604a13af801226271f8048
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/2025May19_finaltracks/FeatureServer
- Layer: `nws_dat_damage_pnts` (`esriGeometryPoint`)
- Owner: `NWS.TSA_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
