# BioMap Core Habitat and CNL Source — Core Habitat

WorldWideView Rust data-source package for `arcgis.91708e0472a3.l0`.

ArcGIS FeatureServer layer 'Core Habitat' from 'BioMap  Core Habitat and CNL   Source: MassGIS'. Elements of BioMap: 1) Core Habitat identifies areas critical for the long-term persistence of rare species, exemplary natural communities, and resilient ecosystems; 2} Critical Natural Landscape identifies large landscapes minimally impacted by development and buffers to core habitats and coastal areas, both of which enhance connectivity and resil

- ArcGIS item: https://www.arcgis.com/home/item.html?id=91708e0472a3421384d85fcb0ea382f0
- Service: https://arcgisserver.digital.mass.gov/arcgisserver/rest/services/AGOL/BioMap_Elements/FeatureServer
- Layer: `Core Habitat` (`esriGeometryPolygon`)
- Owner: `MassEOEEA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
