# Tornado Start Locations: Tornado_Start_Locations

WorldWideView Rust data-source package for `arcgis.f73ddfdfe825.l0`.

ArcGIS FeatureServer layer 'Tornado_Start_Locations' from 'Tornado Start Locations'. Layer with tornado start locations, intensity, EF class, peak winds, length/width, fatalities/injuries, and date. There is also a layer for tornado end locations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f73ddfdfe82546deaf1b77f864e8b163
- Service: https://services5.arcgis.com/ZqUZ99cjRiEOyN05/arcgis/rest/services/Tornado_Start_Locations/FeatureServer
- Layer: `Tornado_Start_Locations` (`esriGeometryPoint`)
- Owner: `msp.seocgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
