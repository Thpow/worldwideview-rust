# Flood Risk and Flood Events Map — Flood Events

WorldWideView Rust data-source package for `arcgis.02f0ca7085da.l2`.

ArcGIS FeatureServer layer 'Flood Events' from 'Flood Risk and Flood Events Map_WFL1'. This map provides an overview of local flood risk by combining designated floodplain boundaries with documented historical flood events. It is designed to assist planners, emergency managers, and the public in identifying flood-prone areas and understanding spatial patterns of past flooding.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=02f0ca7085da41189aa21394fd89c7b0
- Service: https://services6.arcgis.com/3R3y1KXaPJ9BFnsU/arcgis/rest/services/Flood_Risk_and_Flood_Events_Map_WFL1/FeatureServer
- Layer: `Flood Events` (`esriGeometryPoint`)
- Owner: `wrajamaica_GOJ`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
