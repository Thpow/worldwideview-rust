# U.S. Drought Monitor

WorldWideView Rust data-source package for `arcgis.f289ed4f6a25.l0`.

ArcGIS FeatureServer layer 'U.S. Drought Monitor' from 'US Drought Monitor'. The U.S. Drought Monitor is a map released every Thursday, showing parts of the U.S. that are in drought. The map uses five classifications: abnormally dry (D0), showing areas that may be going into or are coming out of drought, and four levels of drought: moderate (D1), severe (D2), extreme (D3) and exceptional (D4).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f289ed4f6a254333ae39cada4e419a04
- Service: https://services5.arcgis.com/0OTVzJS4K09zlixn/arcgis/rest/services/U_S__Drought_Monitor/FeatureServer
- Layer: `U.S. Drought Monitor` (`esriGeometryPolygon`)
- Owner: `cpoulsen2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
