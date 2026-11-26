# South Portland Waterfront Analysis — BusStops

WorldWideView Rust data-source package for `arcgis.a777d886f14f.l105`.

ArcGIS FeatureServer layer 'BusStops' from 'South Portland Waterfront Analysis_WFL1'. Master map of South Portland waterfront analysis. Analysis used the new dynamic flood inundation model to assess impacts to resources from 3.0 feet and 3.9 feet of sea level rise with and without a 100 year storm.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a777d886f14f4fa487f7f3724204cd6a
- Service: https://services3.arcgis.com/0UEH6aSHSRlnunGR/arcgis/rest/services/South_Portland_Waterfront_Analysis_WFL1/FeatureServer
- Layer: `BusStops` (`esriGeometryPoint`)
- Owner: `MattJablonski`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
