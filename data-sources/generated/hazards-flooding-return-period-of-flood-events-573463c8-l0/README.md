# Hazards - Flooding — Return Period of Flood Events

WorldWideView Rust data-source package for `arcgis.573463c83bff.l0`.

ArcGIS FeatureServer layer 'Return Period of Flood Events' from 'Hazards - Flooding'. Collection of Flooding data for the Queenstown Lakes area, including rainfall, damburst, and return period of flood events.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=573463c83bff46b18abb420eeedc089d
- Service: https://gis.qldc.govt.nz/server/rest/services/Hazards/Flooding/FeatureServer
- Layer: `Return Period of Flood Events` (`esriGeometryPolyline`)
- Owner: `QLDCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
