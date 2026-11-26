# DMA — DMA Boundaries

WorldWideView Rust data-source package for `arcgis.bf3bdc3e873b.l0`.

ArcGIS FeatureServer layer 'DMA Boundaries' from 'DMA'. Explore Designated Market Areas (DMAs) for the US.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bf3bdc3e873b40339efc77cb0f147bc9
- Service: https://services.arcgis.com/AgwDJMQH12AGieWa/arcgis/rest/services/DMA/FeatureServer
- Layer: `DMA Boundaries` (`esriGeometryPolygon`)
- Owner: `EsriMedia`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
