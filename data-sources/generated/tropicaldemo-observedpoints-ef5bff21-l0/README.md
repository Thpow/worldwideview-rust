# Tropical Demo — Observed Points

WorldWideView Rust data-source package for `arcgis.ef5bff2132c5.l0`.

ArcGIS FeatureServer layer 'ObservedPoints' from 'TropicalDemo'. This is a demo map service depicting WDT's aggregation of National Hurricane Center and Joint Typhoon Warning Center tropical storm forecasts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ef5bff2132c54d09983f2b7475a69eb6
- Service: https://services3.arcgis.com/JOypWeOZPtHhJu3m/arcgis/rest/services/TropicalDemo/FeatureServer
- Layer: `ObservedPoints` (`esriGeometryPoint`)
- Owner: `mgaffner_WDT`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
