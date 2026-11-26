# Wetlands (Open Data) — Heathlands

WorldWideView Rust data-source package for `arcgis.a235e3e75b68.l0`.

ArcGIS FeatureServer layer 'Heathlands' from 'Wetlands (Open Data)'. Locations of wetlands in Northland. For public use in the Biodiversity Wetlands map and Open Data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a235e3e75b684dab8637c75d8789570f
- Service: https://services2.arcgis.com/J8errK5dyxu7Xjf7/arcgis/rest/services/NorthlandWetlandsPublic/FeatureServer
- Layer: `Heathlands` (`esriGeometryPolygon`)
- Owner: `NRC_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
