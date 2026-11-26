# National Channel Framework — ChannelLine

WorldWideView Rust data-source package for `arcgis.9227967a2748.l0`.

ArcGIS FeatureServer layer 'ChannelLine' from 'National_Channel_Framework'. This service shows all navigation channels maintained by USACE districts that have completed all or portions of the National Channel Framework through eHydro.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9227967a2748410983352b501c0c7b39
- Service: https://services7.arcgis.com/n1YM8pTrFmm7L4hs/arcgis/rest/services/National_Channel_Framework/FeatureServer
- Layer: `ChannelLine` (`esriGeometryPolyline`)
- Owner: `eHydroPublisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
