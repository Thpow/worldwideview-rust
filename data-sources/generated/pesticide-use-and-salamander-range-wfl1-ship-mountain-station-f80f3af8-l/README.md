# Pesticide Use and Salamander Range — Ship Mountain Station

WorldWideView Rust data-source package for `arcgis.f80f3af822ea.l6`.

ArcGIS FeatureServer layer 'Ship Mountain Station' from 'Pesticide Use and Salamander Range_WFL1'. 2018 pesticide use in the Smith River watershed calculated in square feet of treated area divided by township is shown in yellow circles. The Del Norte salamander habitat range is shown with a lime green line.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f80f3af822ea4b9bacf0bf2ea8fc9d1e
- Service: https://services5.arcgis.com/wXYNaciObHUosEnt/arcgis/rest/services/Pesticide_Use_and_Salamander_Range_WFL1/FeatureServer
- Layer: `Ship Mountain Station` (`esriGeometryPoint`)
- Owner: `mriddle01`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
