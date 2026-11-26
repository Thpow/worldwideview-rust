# Oregon Fish Habitat Distribution — Bull Trout

WorldWideView Rust data-source package for `arcgis.530ff1d6fc18.l1`.

ArcGIS FeatureServer layer 'Bull Trout' from 'Oregon Fish Habitat Distribution'. To provide an inventory of fish habitat distribution for documentation, mapping and analysis.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=530ff1d6fc1843868eba1714ae0e958f
- Service: https://nrimp.dfw.state.or.us/arcgis/rest/services/FHD/OregonFishHabitatDistribution2/FeatureServer
- Layer: `Bull Trout` (`esriGeometryPolyline`)
- Owner: `OR_FRAMEWORK`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
