# MNR Railway — MNR ORWN Track

WorldWideView Rust data-source package for `arcgis.036ff08683f8.l0`.

ArcGIS FeatureServer layer 'MNR_ORWN_Track' from 'MNR_Railway'. Ontario Ministry of Natural Resources and Forestry (OMNRF) ORWN Track data showing location and attributes of railways across SDG and City of Cornwall (for reference purposes). Last data download from GeoHub March 2026.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=036ff08683f844e682a63d430fcfab79
- Service: https://services5.arcgis.com/zEv9BLFdYq38maPG/arcgis/rest/services/MNR_Railway/FeatureServer
- Layer: `MNR_ORWN_Track` (`esriGeometryPolyline`)
- Owner: `Sade`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
