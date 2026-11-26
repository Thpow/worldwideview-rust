# Utah Railroad Mileposts: Railroad_Mileposts

WorldWideView Rust data-source package for `arcgis.894928d3d26b.l0`.

ArcGIS FeatureServer layer 'Railroad_Mileposts' from 'Utah Railroad Mileposts'. Railroad mileposts are used to reference locations along railroads by the closest quarter milepost number and railroad division name. The points are intended to improve dispatch of emergency services along mainline railroads.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=894928d3d26b44a9b71ebdd99bb05650
- Service: https://services1.arcgis.com/99lidPhWCzftIe9K/arcgis/rest/services/Railroad_Mileposts/FeatureServer
- Layer: `Railroad_Mileposts` (`esriGeometryPoint`)
- Owner: `UtahAGRC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
