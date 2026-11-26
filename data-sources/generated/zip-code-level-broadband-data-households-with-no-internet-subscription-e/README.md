# Zip Code Level Broadband Data — Households with No Internet Subscription

WorldWideView Rust data-source package for `arcgis.ef033b25aef6.l6`.

ArcGIS FeatureServer layer 'Households with No Internet Subscription' from 'Zip Code Level Broadband Data'. This map brings together Microsoft and Ookla speed data, ACS data on connectivity and poverty, and FCC 477 data on fixed broadband deployment.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ef033b25aef6470886a9a6136e67b2d0
- Service: https://services3.arcgis.com/3FL1kr7L4LvwA2Kb/arcgis/rest/services/Zip_Code_Level_Broadband_Data_Explorer_WFL1/FeatureServer
- Layer: `Households with No Internet Subscription` (`esriGeometryPolygon`)
- Owner: `ashley.benitez_CT`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
