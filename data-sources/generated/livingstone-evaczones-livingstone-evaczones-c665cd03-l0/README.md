# Livingstone EvacZones

WorldWideView Rust data-source package for `arcgis.c665cd03b766.l0`.

ArcGIS FeatureServer layer 'Livingstone_EvacZones' from 'Livingstone_EvacZones'. Council storm tide evacuation zones.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c665cd03b76645ddb4e41d103d18193d
- Service: https://services1.arcgis.com/vkTwD8kHw2woKBqV/arcgis/rest/services/Livingstone_EvacZones/FeatureServer
- Layer: `Livingstone_EvacZones` (`esriGeometryPolygon`)
- Owner: `SDCCPlanning_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
