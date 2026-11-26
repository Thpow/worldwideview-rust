# NOAA River Gauges ViewLayer — NOAA River Gauges

WorldWideView Rust data-source package for `arcgis.506b3529edf0.l0`.

ArcGIS FeatureServer layer 'NOAA River Gauges' from 'NOAA_River_Gauges_ViewLayer'. NWS river gauge locations. Locations plotted from the NWS website and refined by RPW staff using imagery.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=506b3529edf04944a76b919408876ee7
- Service: https://services1.arcgis.com/zC7pGkrIoR451W0i/arcgis/rest/services/NOAA_River_Gauges_ViewLayer/FeatureServer
- Layer: `NOAA River Gauges` (`esriGeometryPoint`)
- Owner: `cshostal_RPW`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
