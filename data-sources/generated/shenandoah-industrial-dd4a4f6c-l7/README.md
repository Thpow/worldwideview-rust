# shenandoah — industrial

WorldWideView Rust data-source package for `arcgis.dd4a4f6cf4db.l7`.

ArcGIS FeatureServer layer 'industrial' from 'shenandoah'. The VPDES points represent the amount of wastewater effluent returned to streams and were used in the calculation of accumulated wastewater and wastewater ratio in the Shenandoah River watershed. The result provides a screening-level view of river segments that receive treated or engineered water which may contain Endocrine Disrupting Chemicals tha

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dd4a4f6cf4db4183b5389653caeca2bf
- Service: https://services.arcgis.com/v01gqwM5QqNysAAi/arcgis/rest/services/shenandoah/FeatureServer
- Layer: `industrial` (`esriGeometryPoint`)
- Owner: `ckandel@usgs.gov_USGS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
