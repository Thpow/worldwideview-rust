# Traffic Signals and Pedestrian Signals: signals

WorldWideView Rust data-source package for `arcgis.e6eb94d1e7cc.l0`.

ArcGIS FeatureServer layer 'signals' from 'Traffic Signals and Pedestrian Signals'. Point layer identifying the location and basic attributes of traffic and pedestrian signals in Austin, TX.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e6eb94d1e7cc45c2ac452af6ae6aa534
- Service: https://services.arcgis.com/0L95CJ0VTaxqcmED/arcgis/rest/services/TRANSPORTATION_signals2/FeatureServer
- Layer: `signals` (`esriGeometryPoint`)
- Owner: `ATD_Publisher_Scripts`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
