# Auckland Tsunami Evacuation Zones — EM Evacuation Zone MultipartT1

WorldWideView Rust data-source package for `arcgis.b6e3c7b64d87.l0`.

ArcGIS FeatureServer layer 'EM_EvacuationZone_MultipartT1' from 'Auckland Tsunami Evacuation Zones'. This layer represents the tsunami evacuation zones for Auckland, including the Red shore and marine threat zone and the Yellow land threat zone, as per recent safety guidelines for use in the public app Auckland Hazards Viewer. Initially data loaded to AGOL in response to increased public demand during a public Tsunami Warning event on 5/03/2021, d

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b6e3c7b64d8749419441f7ebf1bf8825
- Service: https://services1.arcgis.com/n4yPwebTjJCmXB6W/arcgis/rest/services/Tsunami_Evacuation_Zones/FeatureServer
- Layer: `EM_EvacuationZone_MultipartT1` (`esriGeometryPolygon`)
- Owner: `AC_owner`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
