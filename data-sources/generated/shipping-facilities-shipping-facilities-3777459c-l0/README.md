# Shipping Facilities

WorldWideView Rust data-source package for `arcgis.3777459c9d5d.l0`.

ArcGIS FeatureServer layer 'Shipping Facilities' from 'Shipping Facilities'. This data is kept by DHSEM in the event of emergency response due to terrorism, natural or manmade disasters, etc.. Data Source is HIFLD- 2006.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3777459c9d5d42e090ae39b0c2988432
- Service: https://services3.arcgis.com/XQfPLTVDElDOMEad/arcgis/rest/services/Shipping_Facilities/FeatureServer
- Layer: `Shipping Facilities` (`esriGeometryPoint`)
- Owner: `Nuvia.E.Villamizar_wvdhsem`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
