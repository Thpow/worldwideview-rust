# Yosemite National Park - Fire Danger Rating Areas and Fire Danger Ratings 2023 — YOSE FDR Aand

WorldWideView Rust data-source package for `arcgis.7910f4c099a5.l0`.

ArcGIS FeatureServer layer 'YOSE_FDRAandFireDangerRatings2023' from 'Yosemite National Park - Fire Danger Rating Areas and Fire Danger Ratings 2023'. Feature layer generated from Join Features via the FDRANUM column between the Fire Danger Rating Areas (FDRAs) feature layer and FDRA Dispatch Levels table. Dispatch levels of Low / Medium / High correspond to the amount of equipment, aircraft, and suppression crews that are dispatched to a fire and update daily.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7910f4c099a544dea5cc6969bf8be2f6
- Service: https://services1.arcgis.com/fBc8EJBxQRMcHlei/arcgis/rest/services/YOSE_FDRAandFireDangerRatings2023/FeatureServer
- Layer: `YOSE_FDRAandFireDangerRatings2023` (`esriGeometryPolygon`)
- Owner: `YOSE_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
