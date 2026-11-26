# Protected Rivers

WorldWideView Rust data-source package for `arcgis.f3c5422ab207.l0`.

ArcGIS FeatureServer layer 'Protected_Rivers' from 'Protected_Rivers'. The river corridor layer is a subset of the digital information contained in the 1:100,000 U.S. Geological Survey Hydrography Digital Line Graph Data for the State of Georgia. The file contains the digital stream reach representations that are impacted by the Georgia State Law that defines "the protection of river corridors" (HB No. 643, see refere

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f3c5422ab207498e8fa3deeaf31c7263
- Service: https://services.arcgis.com/9scQWTgPOi3GxJRr/arcgis/rest/services/Protected_Rivers/FeatureServer
- Layer: `Protected_Rivers` (`esriGeometryPolyline`)
- Owner: `PMelserGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
