# Cairns Area Plan of Management — Sensitive Locations

WorldWideView Rust data-source package for `arcgis.91185af2bf51.l40`.

ArcGIS FeatureServer layer 'Sensitive Locations' from 'Cairns Area Plan of Management '. A layer containing the Cairns Area Plan of Management (CAPOM) datasets, including boundary, sectors, sensitive locations, level of use at locations, reef anchorages, and bad weather anchorages for large vessels.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=91185af2bf514319990d4f70c1896373
- Service: https://services-ap1.arcgis.com/8gXWSCxaJlFIfiTr/arcgis/rest/services/Cairns_Area_Plan_of_Management_20/FeatureServer
- Layer: `Sensitive Locations` (`esriGeometryPolygon`)
- Owner: `gbrmpa_open_data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
