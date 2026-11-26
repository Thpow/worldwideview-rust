# NSW poverty

WorldWideView Rust data-source package for `arcgis.1c8728991b3b.l0`.

ArcGIS FeatureServer layer 'NSW_poverty' from 'NSW_poverty'. People living in poverty is defined as those living in household with income 50% of the median equivalised household disposable income after housing costs.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1c8728991b3b488b950a65896b5abb16
- Service: https://services3.arcgis.com/iR1gOFe0FlzMQ2yd/arcgis/rest/services/NSW_poverty/FeatureServer
- Layer: `NSW_poverty` (`esriGeometryPolygon`)
- Owner: `Yogi.Vidyattama@canberra.edu.au_Canberra`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
