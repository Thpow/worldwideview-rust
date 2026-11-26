# Cairns EvacZones

WorldWideView Rust data-source package for `arcgis.7dd00283cf86.l0`.

ArcGIS FeatureServer layer 'Cairns_EvacZones' from 'Cairns_EvacZones'. Council storm tide evacuation zones.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7dd00283cf86493daad5b2802b9f6454
- Service: https://services1.arcgis.com/vkTwD8kHw2woKBqV/arcgis/rest/services/Cairns_EvacZones/FeatureServer
- Layer: `Cairns_EvacZones` (`esriGeometryPolygon`)
- Owner: `SDCCPlanning_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
