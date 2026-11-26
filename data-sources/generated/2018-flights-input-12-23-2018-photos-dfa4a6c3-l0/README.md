# 2018 Flights Input

WorldWideView Rust data-source package for `arcgis.dfa4a6c3e18b.l0`.

ArcGIS FeatureServer layer '12/23/2018 Photos' from '2018_Flights_Input'. This Feature Service displays the locations of, and links to, aerial photos captured by the Pipeline Air Force along the West Virginia and western Virginia portions of the Atlantic Coast Pipeline route in 2018.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dfa4a6c3e18b4d44ac4c98f61f028fa2
- Service: https://services6.arcgis.com/cGI8zn9Oo7U9dF6z/arcgis/rest/services/2018_Flights/FeatureServer
- Layer: `12/23/2018 Photos` (`esriGeometryPoint`)
- Owner: `CSI_TEAM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
