# Watershed Streams — Stream clip merge

WorldWideView Rust data-source package for `arcgis.411bdc7304cc.l4`.

ArcGIS FeatureServer layer 'Stream_clip_merge' from 'Watershed_Streams'. These are the streams within the sub-watersheds that the sPower solar farm sites will be placed.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=411bdc7304cc4f289d72554c360740bb
- Service: https://services.arcgis.com/ak2bo87wLfUpMrt1/arcgis/rest/services/Watershed_Streams/FeatureServer
- Layer: `Stream_clip_merge` (`esriGeometryPolyline`)
- Owner: `bzizzami_urichmond`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
