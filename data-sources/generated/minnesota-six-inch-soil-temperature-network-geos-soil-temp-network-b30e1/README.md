# Minnesota Six-Inch Soil Temperature Network — Geos Soil Temp Network

WorldWideView Rust data-source package for `arcgis.b30e1b9916ea.l0`.

ArcGIS FeatureServer layer 'Geos Soil Temp Network' from 'Minnesota Six-Inch Soil Temperature Network'. In areas of the state where fall nitrogen fertilizer application is appropriate, Minnesota's nitrogen fertilizer best management practices (BMPs) for nitrogen use recommend that fall application of urea (46-0-0) and anhydrous ammonia (82-0-0) be delayed until soil temperatures at a six-inch depth stabilize below 50 degrees F. Ammonia (NH3) is one o

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b30e1b9916ea4a739670330d91f02a5d
- Service: https://enterprise.gisdata.mn.gov/aghost/rest/services/us_mn_state_mda/geos_soil_temp_network/FeatureServer
- Layer: `Geos Soil Temp Network` (`esriGeometryPoint`)
- Owner: `commons_etl_user`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
