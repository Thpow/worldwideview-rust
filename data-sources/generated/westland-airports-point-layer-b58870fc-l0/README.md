# Westland Airports — Point layer

WorldWideView Rust data-source package for `arcgis.b58870fce723.l0`.

ArcGIS FeatureServer layer 'Point layer' from 'Westland Airports'. collate aerodromes, heliports and airports relevant to Westland area

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b58870fce7234ddfb0c45151a353f516
- Service: https://services7.arcgis.com/Ycfl2JpmVtmmdeQE/arcgis/rest/services/Westland_Airports/FeatureServer
- Layer: `Point layer` (`esriGeometryPoint`)
- Owner: `ViaStradaGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
