# Natural Gas Storage Regions: Natural_Gas_Storage_Regions

WorldWideView Rust data-source package for `arcgis.1175d62a1b35.l0`.

ArcGIS FeatureServer layer 'Natural_Gas_Storage_Regions' from 'Natural Gas Storage Regions'. Natural gas storage regions in the lower 48 States as defined by the U.S. Energy Information Administration's "Weekly Natural Gas Storage Report". Classification was implemented on 11/19/2015.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1175d62a1b354fafb104638ed0097fa6
- Service: https://services7.arcgis.com/FGr1D95XCGALKXqM/arcgis/rest/services/Natural_Gas_Storage_Regions/FeatureServer
- Layer: `Natural_Gas_Storage_Regions` (`esriGeometryPolygon`)
- Owner: `EIA.gov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
