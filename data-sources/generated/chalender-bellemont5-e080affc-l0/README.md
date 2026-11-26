# Chalender — Bellemont5

WorldWideView Rust data-source package for `arcgis.e080affc213e.l0`.

ArcGIS FeatureServer layer 'Bellemont5' from 'Chalender'. A tornado that occured on October 06, 2010 in a mostly remote area along the Mogollon Rim in northern Arizona. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e080affc213e4692974775400f244a7a
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Bellemont5/FeatureServer
- Layer: `Bellemont5` (`esriGeometryPoint`)
- Owner: `NWS.FGZ_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
