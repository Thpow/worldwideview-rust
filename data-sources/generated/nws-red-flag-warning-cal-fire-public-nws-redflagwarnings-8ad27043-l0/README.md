# NWS Red Flag Warning CAL FIRE Public — NWS Red Flag Warnings

WorldWideView Rust data-source package for `arcgis.8ad270436eda.l0`.

ArcGIS FeatureServer layer 'NWS_RedFlagWarnings' from 'NWS Red Flag Warning CAL FIRE Public'. This is a subset of the National Weather Servive (NWS) Severe Events features services hosted by CAL FIRE for public sharing. Events are filtered to only show "Red Flag Warning" events and are refreshed periodically directly from the NWS.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8ad270436eda4125b6b395348a9cb57d
- Service: https://services1.arcgis.com/jUJYIo9tSA7EHvfZ/arcgis/rest/services/NWS_Red_Flag_Warning_CAL_FIRE_Public/FeatureServer
- Layer: `NWS_RedFlagWarnings` (`esriGeometryPolygon`)
- Owner: `ITS.GIS.CALFIRE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
